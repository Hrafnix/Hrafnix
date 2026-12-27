use super::validate::{ConnectionPort, connection_endpoints};
use crate::data::{
    component_instance::ComponentInstance, connection::Connection,
    interface_component::InterfaceComponent, port::Port,
};
use hrafnix_domain::{
    connections::{can_connect, interface_matches},
    port::PortType,
};
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// Maximum total port entries materialized while deriving external requirements.
pub(crate) const MAX_REQUIRED_PORT_GROUP_ENTRIES: usize = 1_000_000;

/// A component/port identifier pair within one containing document.
type Endpoint<'a> = (&'a ComponentKey, &'a PortKey);

/// A single-port endpoint, or a multiport subport identified by its connection index.
type Attachment<'a> = (Endpoint<'a>, Option<usize>);

/// One physically connected network of valid, type-compatible endpoints.
#[derive(Default)]
struct Network<'a> {
    /// Instances owning ordinary endpoints of each type, including optional endpoints.
    real_ports: Vec<(PortType, BTreeSet<&'a ComponentKey>)>,
    /// Exposed ports, bucketed by type, through which an unsatisfied requirement
    /// can leave this component. Bucketing keeps type checks proportional to the
    /// number of distinct types rather than the number of aliases.
    exposed: Vec<(PortType, BTreeSet<&'a PortKey>)>,
}

impl<'a> Network<'a> {
    /// Returns exposed alias buckets that can (`matching`) or cannot carry the
    /// requirement: the same role and domain, where an exposed single port may
    /// stand for a nested multiport.
    fn exposed_buckets(
        &self,
        required_type: PortType,
        matching: bool,
    ) -> impl Iterator<Item = &BTreeSet<&'a PortKey>> + '_ {
        self.exposed.iter().filter_map(move |(port_type, keys)| {
            (interface_matches(*port_type, required_type) == matching).then_some(keys)
        })
    }

    /// Returns exposed single-port buckets that can inherit this requirement.
    fn inheritable_buckets(
        &self,
        required_type: PortType,
    ) -> impl Iterator<Item = &BTreeSet<&'a PortKey>> + '_ {
        self.exposed.iter().filter_map(move |(port_type, keys)| {
            (!port_type.is_multi_port() && interface_matches(*port_type, required_type))
                .then_some(keys)
        })
    }

    /// Checks whether a compatible ordinary endpoint on an instance other than
    /// `component` in this physical network satisfies a requirement of `required_type`.
    ///
    /// Passive [`PortType::PowerRead`] observer ports do not satisfy required power
    /// ports, though power ports satisfy a required `PowerRead` port. Loopback wiring
    /// between ports of the same instance never satisfies its requirements.
    fn satisfies(&self, required_type: PortType, component: &ComponentKey) -> bool {
        self.real_ports.iter().any(|(port_type, owners)| {
            !matches!(port_type, PortType::PowerRead(_))
                && can_connect(required_type, *port_type)
                && owners.iter().any(|&owner| owner != component)
        })
    }
}

/// Cached connectivity of one required endpoint.
#[derive(Default)]
struct EndpointRequirement {
    /// A compatible ordinary endpoint on another instance satisfies this port.
    satisfied: bool,
    /// A matching interface can carry this port's requirement.
    has_exposed: bool,
    /// Interned matching network set, absent when no external requirement is inherited.
    inherited_set: Option<usize>,
}

/// Physically connected networks and cached per-port requirement summaries.
struct Graph<'a> {
    /// Physical networks for each endpoint, kept separate for multiport attachments.
    network_ids: BTreeMap<Endpoint<'a>, BTreeSet<usize>>,
    /// Disjoint networks traversed once, avoiding repeated graph searches.
    networks: Vec<Network<'a>>,
    /// Requirement summaries computed once per required endpoint.
    requirements: BTreeMap<Endpoint<'a>, EndpointRequirement>,
    /// Shared, sorted network sets referenced by endpoint summaries.
    inherited_sets: Vec<Arc<[usize]>>,
}

impl<'a> Graph<'a> {
    /// Builds physical connectivity without resolving referenced files or accepting invalid wires.
    fn new(
        components: &'a [ComponentInstance],
        interfaces: &'a [InterfaceComponent],
        ports: &'a [Port],
        connections: &'a [Connection],
    ) -> Self {
        let mut nodes = BTreeMap::new();
        for (component, ports) in connection_endpoints(components, interfaces, ports) {
            for (port, info) in ports {
                nodes.insert((component, port), info);
            }
        }
        let mut edges: BTreeMap<Attachment<'a>, BTreeSet<Attachment<'a>>> = nodes
            .iter()
            .filter(|(_, info)| !info.port_type.is_some_and(PortType::is_multi_port))
            .map(|(&endpoint, _)| ((endpoint, None), BTreeSet::new()))
            .collect();
        for (index, connection) in connections.iter().enumerate() {
            let source = (connection.source_component(), connection.source_port());
            let destination = (
                connection.destination_component(),
                connection.destination_port(),
            );
            if source != destination
                && let (Some(first), Some(second)) = (nodes.get(&source), nodes.get(&destination))
                && first.compatible_with(*second)
            {
                let source = (
                    source,
                    first
                        .port_type
                        .is_some_and(PortType::is_multi_port)
                        .then_some(index),
                );
                let destination = (
                    destination,
                    second
                        .port_type
                        .is_some_and(PortType::is_multi_port)
                        .then_some(index),
                );
                link(&mut edges, source, destination);
            }
        }
        let mut graph = Self {
            network_ids: BTreeMap::new(),
            networks: Vec::new(),
            requirements: BTreeMap::new(),
            inherited_sets: Vec::new(),
        };
        let mut visited = BTreeSet::new();
        for &attachment in edges.keys() {
            if visited.contains(&attachment) {
                continue;
            }
            let index = graph.networks.len();
            let mut network = Network::default();
            let mut pending = vec![attachment];
            while let Some(attachment) = pending.pop() {
                if !visited.insert(attachment) {
                    continue;
                }
                let (endpoint, _) = attachment;
                graph.network_ids.entry(endpoint).or_default().insert(index);
                if let Some(ConnectionPort {
                    port_type: Some(port_type),
                    is_interface,
                }) = nodes.get(&endpoint)
                {
                    if *is_interface {
                        if let Some((_, keys)) = network
                            .exposed
                            .iter_mut()
                            .find(|(kind, _)| kind == port_type)
                        {
                            keys.insert(endpoint.1);
                        } else {
                            network
                                .exposed
                                .push((*port_type, BTreeSet::from([endpoint.1])));
                        }
                    } else if let Some((_, owners)) = network
                        .real_ports
                        .iter_mut()
                        .find(|(kind, _)| kind == port_type)
                    {
                        owners.insert(endpoint.0);
                    } else {
                        network
                            .real_ports
                            .push((*port_type, BTreeSet::from([endpoint.0])));
                    }
                }
                if let Some(neighbors) = edges.get(&attachment) {
                    pending.extend(neighbors.iter().copied());
                }
            }
            graph.networks.push(network);
        }
        graph.cache_requirements(components);
        graph
    }

    /// Summarizes each required endpoint once and interns matching network sets.
    fn cache_requirements(&mut self, components: &'a [ComponentInstance]) {
        let mut interned: BTreeMap<Arc<[usize]>, usize> = BTreeMap::new();
        for component in components {
            for port in component.ports().iter().filter(|port| port.required()) {
                let endpoint = (component.id(), port.id());
                let mut requirement = EndpointRequirement::default();
                let mut inherited = Vec::new();
                if let Some(networks) = self.network_ids.get(&endpoint) {
                    for &index in networks {
                        if let Some(network) = self.networks.get(index) {
                            requirement.satisfied |=
                                network.satisfies(port.port_type(), component.id());
                            requirement.has_exposed |= network
                                .exposed_buckets(port.port_type(), true)
                                .next()
                                .is_some();
                            if network
                                .inheritable_buckets(port.port_type())
                                .next()
                                .is_some()
                            {
                                inherited.push(index);
                            }
                        }
                    }
                }
                if !inherited.is_empty() {
                    let id = if let Some(&id) = interned.get(inherited.as_slice()) {
                        id
                    } else {
                        let id = self.inherited_sets.len();
                        let inherited: Arc<[usize]> = inherited.into();
                        interned.insert(Arc::clone(&inherited), id);
                        self.inherited_sets.push(inherited);
                        id
                    };
                    requirement.inherited_set = Some(id);
                }
                self.requirements.insert(endpoint, requirement);
            }
        }
    }

    /// Returns cached summaries without traversing attachment networks again.
    fn group_requirements<'g>(
        &'g self,
        component: &'a ComponentKey,
        group: &'g [&'a Port],
    ) -> impl Iterator<Item = &'g EndpointRequirement> {
        group
            .iter()
            .filter_map(move |port| self.requirements.get(&(component, port.id())))
    }

    /// Returns the physical networks containing members of `group`.
    fn group_networks(&self, component: &'a ComponentKey, group: &[&'a Port]) -> BTreeSet<usize> {
        group
            .iter()
            .filter_map(|port| self.network_ids.get(&(component, port.id())))
            .flat_map(|networks| networks.iter().copied())
            .collect()
    }

    /// Checks whether any member of `group` is satisfied by a compatible ordinary
    /// endpoint on another instance in its physical network.
    fn is_group_satisfied(&self, component: &'a ComponentKey, group: &[&'a Port]) -> bool {
        self.group_requirements(component, group)
            .any(|requirement| requirement.satisfied)
    }

    /// Checks whether any member of `group` reaches an exposed port that can carry its requirement.
    fn has_exposed_for_group(&self, component: &'a ComponentKey, group: &[&'a Port]) -> bool {
        self.group_requirements(component, group)
            .any(|requirement| requirement.has_exposed)
    }

    /// Collects exposed interface ports in `networks` that can (`matching`) or
    /// cannot carry a requirement of `required_type`.
    fn exposed_in(
        &self,
        networks: &BTreeSet<usize>,
        required_type: PortType,
        matching: bool,
    ) -> BTreeSet<&'a PortKey> {
        networks
            .iter()
            .filter_map(|&index| self.networks.get(index))
            .flat_map(|network| network.exposed_buckets(required_type, matching))
            .flatten()
            .copied()
            .collect()
    }

    /// Collects exposed single ports in `networks` that inherit a requirement of
    /// `required_type`.
    ///
    /// Exposed multiports are already reported by validation and never inherit, so
    /// a derived group cannot mix single and multi types.
    fn inheritable_in(
        &self,
        networks: &BTreeSet<usize>,
        required_type: PortType,
    ) -> BTreeSet<&'a PortKey> {
        networks
            .iter()
            .filter_map(|&index| self.networks.get(index))
            .flat_map(|network| network.inheritable_buckets(required_type))
            .flatten()
            .copied()
            .collect()
    }
}

/// Adds an undirected physical wire edge.
fn link<'a>(
    edges: &mut BTreeMap<Attachment<'a>, BTreeSet<Attachment<'a>>>,
    first: Attachment<'a>,
    second: Attachment<'a>,
) {
    edges.entry(first).or_default().insert(second);
    edges.entry(second).or_default().insert(first);
}

/// Strict containment flags for one set among its peers.
#[derive(Clone, Copy, Default)]
struct Containment {
    /// Another set is a strict subset of this one.
    has_subset: bool,
    /// This set is a strict subset of another one.
    has_superset: bool,
}

/// Group membership for one port, with an optional dense bitmap.
struct ContainmentPosting {
    /// Sorted indices into the size-ordered groups.
    indices: Vec<usize>,
    /// Bitmap omitted when it would be larger than the sparse index list.
    words: Vec<u64>,
}

impl ContainmentPosting {
    /// Builds a bitmap only when its word count does not exceed the posting count.
    fn new(indices: Vec<usize>, word_count: usize) -> Self {
        let words = if indices.len() >= word_count {
            let mut words = vec![0; word_count];
            for &index in &indices {
                if let Some(word) = words.get_mut(index / 64) {
                    *word |= 1_u64 << (index % 64);
                }
            }
            words
        } else {
            Vec::new()
        };
        Self { indices, words }
    }

    /// Checks membership using the bitmap when available.
    fn contains(&self, index: usize) -> bool {
        if self.words.is_empty() {
            self.indices.binary_search(&index).is_ok()
        } else {
            self.words
                .get(index / 64)
                .is_some_and(|word| word & (1_u64 << (index % 64)) != 0)
        }
    }
}

/// Finds strict subset/superset relations among `sets`.
///
/// Intersects all members' postings, restricted to strictly larger groups.
/// Dense postings use bitmaps; rare members retain sparse lists to keep memory
/// proportional to the input rather than the number of groups times distinct ports.
fn strict_containment<T: Ord>(sets: &[&BTreeSet<T>]) -> Vec<Containment> {
    let mut ordered: Vec<_> = sets.iter().copied().enumerate().collect();
    ordered.sort_unstable_by_key(|(_, set)| set.len());
    let word_count = sets.chunks(64).len();
    let mut members: BTreeMap<&T, Vec<usize>> = BTreeMap::new();
    for (index, (_, set)) in ordered.iter().enumerate() {
        for member in *set {
            members.entry(member).or_default().push(index);
        }
    }
    let members: BTreeMap<_, _> = members
        .into_iter()
        .map(|(member, indices)| (member, ContainmentPosting::new(indices, word_count)))
        .collect();
    let mut containment = vec![Containment::default(); sets.len()];
    let mut has_subset = vec![0_u64; word_count];
    let mut postings = Vec::new();
    for &(original, set) in &ordered {
        let first_larger = ordered.partition_point(|(_, other)| other.len() <= set.len());
        if set.is_empty() || first_larger == ordered.len() {
            continue;
        }
        postings.clear();
        postings.extend(set.iter().filter_map(|member| members.get(member)));
        postings.sort_unstable_by_key(|posting| posting.indices.len());
        let Some((first, rest)) = postings.split_first() else {
            continue;
        };
        let mut has_superset = false;
        if first.words.is_empty() {
            let start = first.indices.partition_point(|&index| index < first_larger);
            for &index in first.indices.iter().skip(start) {
                if rest.iter().all(|posting| posting.contains(index)) {
                    has_superset = true;
                    if let Some(word) = has_subset.get_mut(index / 64) {
                        *word |= 1_u64 << (index % 64);
                    }
                }
            }
        } else {
            // The rarest member is dense, so every other posting also has a bitmap.
            let start = first_larger / 64;
            for (index, (&word, subsets)) in first
                .words
                .iter()
                .zip(&mut has_subset)
                .enumerate()
                .skip(start)
            {
                let mut candidates = word;
                if index == start {
                    candidates &= u64::MAX << (first_larger % 64);
                }
                for posting in rest {
                    if candidates == 0 {
                        break;
                    }
                    candidates &= posting.words.get(index).copied().unwrap_or_default();
                }
                *subsets |= candidates;
                has_superset |= candidates != 0;
            }
        }
        if let Some(flags) = containment.get_mut(original) {
            flags.has_superset = has_superset;
        }
    }
    for (index, &(original, _)) in ordered.iter().enumerate() {
        if let Some(flags) = containment.get_mut(original) {
            flags.has_subset = has_subset
                .get(index / 64)
                .is_some_and(|word| word & (1_u64 << (index % 64)) != 0);
        }
    }
    containment
}

/// Returns valid alternative groups plus singleton requirements for ungrouped ports.
///
/// Invalid groups are diagnosed by explicit validation and never create alias links.
/// Of redundant groups, only the first copy of each group without a contained
/// group applies. Containment checks use distinct key sets, retaining repeated
/// declarations only for diagnostics.
fn port_groups(component: &ComponentInstance) -> PortGroups<'_> {
    let ports: BTreeMap<_, _> = component
        .ports()
        .iter()
        .map(|port| (port.id(), port))
        .collect();
    let mut candidates = BTreeMap::new();
    let mut invalid = Vec::new();
    for keys in component.required_port_groups() {
        let key_set: BTreeSet<_> = keys.iter().collect();
        let group: Vec<_> = keys
            .iter()
            .filter_map(|key| ports.get(key).copied())
            .collect();
        let valid = !group.is_empty()
            && key_set.len() == keys.len()
            && group.len() == keys.len()
            && group.iter().all(|port| port.required())
            && group.first().is_some_and(|first| {
                group
                    .iter()
                    .all(|port| port.port_type() == first.port_type())
            });
        if valid {
            let (_, declarations) = candidates
                .entry(key_set)
                .or_insert_with(|| (group, Vec::new()));
            declarations.push(keys.as_slice());
        } else {
            invalid.push(keys.as_slice());
        }
    }
    let key_sets: Vec<_> = candidates.keys().collect();
    let containment = strict_containment(&key_sets);
    let mut covered = BTreeSet::new();
    let mut groups = Vec::new();
    for ((keys, (group, declarations)), containment) in candidates.into_iter().zip(containment) {
        for (index, declaration) in declarations.into_iter().enumerate() {
            if index != 0 || containment.has_subset || containment.has_superset {
                invalid.push(declaration);
            }
        }
        // Repeated copies and groups containing another group are implied by the
        // first copy or the contained group, so only those apply. Their members are
        // still covered, so redundant declarations do not cascade into separate
        // per-port requirements.
        covered.extend(keys);
        if !containment.has_subset {
            groups.push(group);
        }
    }
    for port in component.ports() {
        if port.required() && !covered.contains(port.id()) {
            groups.push(vec![port]);
        }
    }
    PortGroups {
        valid: groups,
        invalid,
    }
}

/// Checked alternatives and invalid declarations sharing the same validation rules.
struct PortGroups<'a> {
    /// Valid alternatives and remaining singleton requirements.
    valid: Vec<Vec<&'a Port>>,
    /// Invalid saved groups, including repeated copies and subset/superset groups.
    invalid: Vec<&'a [PortKey]>,
}

/// Derives external requirements from child snapshots and internal wiring.
///
/// Returns a localized error before materializing more than the fixed expansion budget.
pub(crate) fn derive_required_port_groups(
    components: &[ComponentInstance],
    interfaces: &[InterfaceComponent],
    ports: &[Port],
    connections: &[Connection],
) -> Result<Vec<Vec<PortKey>>, Message> {
    let graph = Graph::new(components, interfaces, ports, connections);
    let mut required: BTreeSet<BTreeSet<&PortKey>> = BTreeSet::new();
    // Only networks with inheritable exposed ports affect the aliases. Disconnected
    // alternatives must not prevent otherwise identical requirements sharing a cache entry.
    let mut inherited: BTreeMap<BTreeSet<usize>, Vec<PortType>> = BTreeMap::new();
    let mut combinations: BTreeMap<BTreeSet<usize>, Vec<PortType>> = BTreeMap::new();
    let mut remaining = MAX_REQUIRED_PORT_GROUP_ENTRIES;
    for component in components {
        for group in port_groups(component).valid {
            let Some(required_type) = group.first().map(|port| port.port_type()) else {
                continue;
            };
            if graph.is_group_satisfied(component.id(), &group) {
                continue;
            }
            let sets: BTreeSet<_> = graph
                .group_requirements(component.id(), &group)
                .filter_map(|requirement| requirement.inherited_set)
                .collect();
            if sets.is_empty() {
                continue;
            }
            let types = combinations.entry(sets.clone()).or_default();
            if types.contains(&required_type) {
                continue;
            }
            types.push(required_type);
            let networks: BTreeSet<_> = sets
                .iter()
                .filter_map(|&id| graph.inherited_sets.get(id))
                .flat_map(|networks| networks.iter().copied())
                .collect();
            if inherited
                .get(&networks)
                .is_some_and(|types| types.contains(&required_type))
            {
                continue;
            }
            for bucket in networks
                .iter()
                .filter_map(|&index| graph.networks.get(index))
                .flat_map(|network| network.inheritable_buckets(required_type))
            {
                reserve_expansion(&mut remaining, bucket.len())?;
            }
            let exposed = graph.inheritable_in(&networks, required_type);
            inherited.entry(networks).or_default().push(required_type);
            if !exposed.is_empty() {
                required.insert(exposed);
            }
        }
    }
    let required: Vec<_> = required.iter().collect();
    Ok(required
        .iter()
        .zip(strict_containment(&required))
        .filter(|(_, containment)| !containment.has_subset)
        .map(|(group, _)| group.iter().map(|&key| key.clone()).collect())
        .collect())
}

/// Reserves expansion entries before allocating aliases or cloning output keys.
fn reserve_expansion(remaining: &mut usize, entries: usize) -> Result<(), Message> {
    *remaining = remaining.checked_sub(entries).ok_or_else(|| {
        MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "files_required_port_expansion_limit",
        )
        .with_param("limit", MAX_REQUIRED_PORT_GROUP_ENTRIES.to_string())
        .build()
    })?;
    Ok(())
}
/// Reports malformed saved snapshot groups and, when `check_connections` is set,
/// requirements without a usable connection.
///
/// Each instance's groups are checked once for both diagnostics, and the
/// connection graph is built only when connections are checked. A requirement
/// that reaches only exposed ports of an incompatible type gets a dedicated
/// diagnostic naming those ports, because it is physically wired out but cannot
/// be inherited.
pub(crate) fn collect_required_port_errors(
    components: &[ComponentInstance],
    interfaces: &[InterfaceComponent],
    ports: &[Port],
    connections: &[Connection],
    check_connections: bool,
    errors: &mut MessageCollector,
) {
    let graph = check_connections.then(|| Graph::new(components, interfaces, ports, connections));
    for component in components {
        let groups = port_groups(component);
        for keys in groups.invalid {
            errors.push(requirement_message(
                "files_invalid_required_port_group",
                component.id(),
                keys.iter(),
                None,
            ));
        }
        let Some(graph) = &graph else {
            continue;
        };
        for group in groups.valid {
            let Some(required_type) = group.first().map(|port| port.port_type()) else {
                continue;
            };
            if required_type == PortType::Unknown {
                continue;
            }
            let satisfied = graph.is_group_satisfied(component.id(), &group)
                || graph.has_exposed_for_group(component.id(), &group);
            if satisfied {
                continue;
            }
            let mismatched = graph.exposed_in(
                &graph.group_networks(component.id(), &group),
                required_type,
                false,
            );
            let ports = group.iter().map(|port| port.id());
            errors.push(if mismatched.is_empty() {
                requirement_message(
                    "files_required_ports_unconnected",
                    component.id(),
                    ports,
                    None,
                )
            } else {
                requirement_message(
                    "files_required_ports_exposed_type_mismatch",
                    component.id(),
                    ports,
                    Some(&mismatched),
                )
            });
        }
    }
}

/// Builds a localized required-port diagnostic without changing endpoint identifiers.
///
/// `exposed` adds an `exposed` parameter listing related interface ports.
fn requirement_message<'a>(
    key: &'static str,
    component: &ComponentKey,
    ports: impl Iterator<Item = &'a PortKey>,
    exposed: Option<&BTreeSet<&'a PortKey>>,
) -> Message {
    let mut params = HashMap::from([
        ("component".into(), component.as_str().into()),
        ("ports".into(), join_keys(ports).into()),
    ]);
    if let Some(exposed) = exposed {
        params.insert("exposed".into(), join_keys(exposed.iter().copied()).into());
    }
    MessageBuilder::new(MessageLevel::Error, MessageCategory::File, key)
        .with_params(params)
        .with_object_path(Path::new(component.as_str()))
        .build()
}

/// Joins port identifiers with commas for diagnostics, using `[]` for an empty group.
fn join_keys<'a>(keys: impl Iterator<Item = &'a PortKey>) -> String {
    let joined = keys.map(PortKey::as_str).collect::<Vec<_>>().join(", ");
    if joined.is_empty() {
        "[]".to_owned()
    } else {
        joined
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_REQUIRED_PORT_GROUP_ENTRIES, reserve_expansion, strict_containment};
    use std::collections::BTreeSet;

    #[test]
    fn expansion_budget_accepts_the_exact_limit_and_rejects_overflow() {
        let mut remaining = MAX_REQUIRED_PORT_GROUP_ENTRIES;
        reserve_expansion(&mut remaining, MAX_REQUIRED_PORT_GROUP_ENTRIES - 1).unwrap();
        reserve_expansion(&mut remaining, 1).unwrap();
        reserve_expansion(&mut remaining, 0).unwrap();
        let error = reserve_expansion(&mut remaining, 1).unwrap_err();
        assert_eq!(remaining, 0);
        assert_eq!(
            error.translate_data().message_key(),
            "files_required_port_expansion_limit"
        );
        assert_eq!(
            error.translate_data().message_params()["limit"],
            MAX_REQUIRED_PORT_GROUP_ENTRIES.to_string()
        );
        let map = hrafnix_translation::generate_translation_map(
            &hrafnix_shareable_string::SharedStringStore::new(),
        );
        for language in ["en", "zh", "de", "es", "fr", "ja", "ko"] {
            let translated = error.translated_message(&map, language).unwrap();
            assert!(translated.as_str().contains("1000000"));
            assert!(!translated.as_str().contains("%{"));
        }
        let mut remaining = MAX_REQUIRED_PORT_GROUP_ENTRIES;
        assert!(reserve_expansion(&mut remaining, MAX_REQUIRED_PORT_GROUP_ENTRIES + 1).is_err());
        assert_eq!(remaining, MAX_REQUIRED_PORT_GROUP_ENTRIES);
    }

    #[test]
    fn densely_overlapping_equal_sized_groups_have_no_strict_containment() {
        let sets: Vec<BTreeSet<_>> = (0_u32..(1 << 18))
            .filter(|mask| mask.count_ones() == 9)
            .map(|mask| (0..18).filter(|bit| mask & (1 << bit) != 0).collect())
            .collect();
        assert_eq!(sets.len(), 48_620);
        let sets: Vec<_> = sets.iter().collect();
        let containment = strict_containment(&sets);
        assert_eq!(containment.len(), sets.len());
        assert!(
            containment
                .iter()
                .all(|flags| !flags.has_subset && !flags.has_superset)
        );
    }

    #[test]
    fn indexed_containment_matches_pairwise_checks_for_mixed_sizes() {
        let sets: Vec<BTreeSet<_>> = (1_u32..(1 << 8))
            .map(|mask| (0..8).filter(|bit| mask & (1 << bit) != 0).collect())
            .collect();
        let sets: Vec<_> = sets.iter().collect();
        for (set, flags) in sets.iter().zip(strict_containment(&sets)) {
            assert_eq!(
                flags.has_subset,
                sets.iter()
                    .any(|other| other.len() < set.len() && other.is_subset(set))
            );
            assert_eq!(
                flags.has_superset,
                sets.iter()
                    .any(|other| other.len() > set.len() && set.is_subset(other))
            );
        }
    }

    #[test]
    fn sparse_postings_intersect_dense_postings_across_bitmap_words() {
        let sets: Vec<_> = (1..=256)
            .flat_map(|id| [BTreeSet::from([0, id]), BTreeSet::from([0, id, id + 256])])
            .collect();
        let sets: Vec<_> = sets.iter().collect();
        for (index, flags) in strict_containment(&sets).iter().enumerate() {
            assert_eq!(flags.has_subset, index % 2 != 0);
            assert_eq!(flags.has_superset, index % 2 == 0);
        }
    }

    #[test]
    fn dense_mixed_size_antichain_has_no_strict_containment() {
        let sets: Vec<BTreeSet<_>> = (0_u32..(1 << 22))
            .filter(|mask| matches!(mask.count_ones(), 11 | 12))
            .filter(|mask| {
                (1..=22)
                    .filter(|id| mask & (1 << (id - 1)) != 0)
                    .sum::<u32>()
                    % 23
                    == 0
            })
            .map(|mask| (1..=22).filter(|id| mask & (1 << (id - 1)) != 0).collect())
            .collect();
        assert_eq!(sets.len(), 58_786);
        let sets: Vec<_> = sets.iter().collect();
        let containment = strict_containment(&sets);
        assert_eq!(containment.len(), sets.len());
        assert!(
            containment
                .iter()
                .all(|flags| !flags.has_subset && !flags.has_superset)
        );
    }
}
