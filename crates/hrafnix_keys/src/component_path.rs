use crate::{ComponentKey, ConstComponentKey};
use hrafnix_shareable_string::SharedStringStore;
use std::cmp::Ordering;
use std::fmt::{Display, Formatter};

/// A compile-time path of validated component keys.
///
/// Always contains at least a root component key, followed by zero or more nested
/// segment keys. Display joins segments with `/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstComponentPath {
    /// The root component key of the path.
    root: ConstComponentKey,
    /// Nested component keys following the root.
    segments: &'static [ConstComponentKey],
}

impl ConstComponentPath {
    /// Creates a compile-time component path from a root key and nested segment keys.
    #[must_use]
    pub const fn new(root: ConstComponentKey, segments: &'static [ConstComponentKey]) -> Self {
        Self { root, segments }
    }

    /// Returns the root component key of the path.
    #[must_use]
    pub const fn root(&self) -> ConstComponentKey {
        self.root
    }

    /// Returns the nested component keys after the root.
    #[must_use]
    pub const fn segments(&self) -> &'static [ConstComponentKey] {
        self.segments
    }

    /// Returns the last component key in the path (the final segment, or the root when there
    /// are no nested segments).
    #[must_use]
    pub const fn last(&self) -> ConstComponentKey {
        match self.segments.last() {
            Some(last) => *last,
            None => self.root,
        }
    }

    /// Iterates over every component key in the path, starting with the root.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = ConstComponentKey> + '_ {
        std::iter::once(self.root).chain(self.segments.iter().copied())
    }
}

impl Display for ConstComponentPath {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.root)?;
        for segment in self.segments {
            write!(f, "/{segment}")?;
        }
        Ok(())
    }
}

/// A validated path of component keys within a model hierarchy.
///
/// Always contains a root [`ComponentKey`] followed by zero or more nested segment keys.
/// Display uses `root/segment1/segment2`. All segments contribute to equality, ordering,
/// hashing, and BLAKE3 hashes. Laundering interns every segment without changing identity.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ComponentPath {
    /// The root component key of the path.
    root: ComponentKey,
    /// Nested component keys following the root.
    segments: Vec<ComponentKey>,
}

impl ComponentPath {
    /// Creates a new `ComponentPath` pointing to a root component.
    #[must_use]
    pub const fn new(root: ComponentKey) -> Self {
        Self {
            root,
            segments: Vec::new(),
        }
    }

    /// Creates a new `ComponentPath` from a root key and nested segment keys.
    #[must_use]
    pub const fn from_parts(root: ComponentKey, segments: Vec<ComponentKey>) -> Self {
        Self { root, segments }
    }

    /// Returns the root component key of the path.
    #[must_use]
    pub const fn root(&self) -> &ComponentKey {
        &self.root
    }

    /// Returns the nested component keys after the root.
    #[must_use]
    pub fn segments(&self) -> &[ComponentKey] {
        &self.segments
    }

    /// Appends a segment key onto the path and returns the updated path.
    #[must_use]
    pub fn with_segment(mut self, segment: impl Into<ComponentKey>) -> Self {
        self.segments.push(segment.into());
        self
    }

    /// Returns a path pointing only to the root component.
    #[must_use]
    pub fn root_path(&self) -> Self {
        Self {
            root: self.root.clone(),
            segments: Vec::new(),
        }
    }

    /// Returns the last component key in the path (the final segment, or the root when there
    /// are no nested segments).
    #[must_use]
    pub fn last(&self) -> &ComponentKey {
        self.segments.last().unwrap_or(&self.root)
    }

    /// Iterates over every component key in the path, starting with the root.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &ComponentKey> {
        std::iter::once(&self.root).chain(self.segments.iter())
    }

    /// Returns the BLAKE3 hash of the complete component path.
    #[must_use]
    pub fn current_blake3_hash(&self) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"ComponentPath");
        let segment_count = u64::try_from(self.segments.len()).unwrap_or(u64::MAX);
        hasher.update(&segment_count.to_le_bytes());
        hasher.update(&self.root.current_blake3_hash());
        for segment in &self.segments {
            hasher.update(&segment.current_blake3_hash());
        }
        *hasher.finalize().as_bytes()
    }

    /// Interns every key in `store` in place, preserving contents and hashes.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.root.launder(store);
        for segment in &mut self.segments {
            segment.launder(store);
        }
    }
}

impl Display for ComponentPath {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.root)?;
        for segment in &self.segments {
            write!(f, "/{segment}")?;
        }
        Ok(())
    }
}

impl From<ComponentKey> for ComponentPath {
    fn from(root: ComponentKey) -> Self {
        Self::new(root)
    }
}

impl From<ConstComponentKey> for ComponentPath {
    fn from(root: ConstComponentKey) -> Self {
        Self::new(root.into())
    }
}

impl From<ConstComponentPath> for ComponentPath {
    fn from(value: ConstComponentPath) -> Self {
        Self::from_parts(
            value.root.into(),
            value
                .segments
                .iter()
                .copied()
                .map(ComponentKey::from)
                .collect(),
        )
    }
}

impl From<&ConstComponentPath> for ComponentPath {
    fn from(value: &ConstComponentPath) -> Self {
        (*value).into()
    }
}

impl<K1, K2> From<(K1, K2)> for ComponentPath
where
    K1: Into<ComponentKey>,
    K2: Into<ComponentKey>,
{
    fn from((k1, k2): (K1, K2)) -> Self {
        Self::new(k1.into()).with_segment(k2)
    }
}

impl<K1, K2, K3> From<(K1, K2, K3)> for ComponentPath
where
    K1: Into<ComponentKey>,
    K2: Into<ComponentKey>,
    K3: Into<ComponentKey>,
{
    fn from((k1, k2, k3): (K1, K2, K3)) -> Self {
        Self::new(k1.into()).with_segment(k2).with_segment(k3)
    }
}

impl<K1, K2, K3, K4> From<(K1, K2, K3, K4)> for ComponentPath
where
    K1: Into<ComponentKey>,
    K2: Into<ComponentKey>,
    K3: Into<ComponentKey>,
    K4: Into<ComponentKey>,
{
    fn from((k1, k2, k3, k4): (K1, K2, K3, K4)) -> Self {
        Self::new(k1.into())
            .with_segment(k2)
            .with_segment(k3)
            .with_segment(k4)
    }
}

impl<K1, K2, K3, K4, K5> From<(K1, K2, K3, K4, K5)> for ComponentPath
where
    K1: Into<ComponentKey>,
    K2: Into<ComponentKey>,
    K3: Into<ComponentKey>,
    K4: Into<ComponentKey>,
    K5: Into<ComponentKey>,
{
    fn from((k1, k2, k3, k4, k5): (K1, K2, K3, K4, K5)) -> Self {
        Self::new(k1.into())
            .with_segment(k2)
            .with_segment(k3)
            .with_segment(k4)
            .with_segment(k5)
    }
}

impl PartialEq<ConstComponentPath> for ComponentPath {
    fn eq(&self, other: &ConstComponentPath) -> bool {
        self.root == other.root
            && self.segments.len() == other.segments.len()
            && self
                .segments
                .iter()
                .zip(other.segments.iter())
                .all(|(left, right)| left == right)
    }
}

impl PartialEq<ComponentPath> for ConstComponentPath {
    fn eq(&self, other: &ComponentPath) -> bool {
        other == self
    }
}

impl PartialEq<&ComponentPath> for ComponentPath {
    fn eq(&self, other: &&ComponentPath) -> bool {
        self == *other
    }
}

impl PartialEq<ComponentPath> for &ComponentPath {
    fn eq(&self, other: &ComponentPath) -> bool {
        *self == other
    }
}

impl PartialOrd<ConstComponentPath> for ComponentPath {
    fn partial_cmp(&self, other: &ConstComponentPath) -> Option<Ordering> {
        let root_order = self.root.as_str().cmp(other.root.as_str());
        if root_order != Ordering::Equal {
            return Some(root_order);
        }
        for (left, right) in self.segments.iter().zip(other.segments.iter()) {
            let segment_order = left.as_str().cmp(right.as_str());
            if segment_order != Ordering::Equal {
                return Some(segment_order);
            }
        }
        Some(self.segments.len().cmp(&other.segments.len()))
    }
}

impl PartialOrd<ComponentPath> for ConstComponentPath {
    fn partial_cmp(&self, other: &ComponentPath) -> Option<Ordering> {
        other.partial_cmp(self).map(Ordering::reverse)
    }
}

/// Creates a compile-time component path from one or more component key literals.
///
/// ```
/// use hrafnix_keys::{ComponentPath, ConstComponentPath, component_path};
/// const PATH: ConstComponentPath = component_path!("subsystem", "valve", "orifice");
/// let path: ComponentPath = PATH.into();
/// assert_eq!(path.root().as_str(), "subsystem");
/// assert_eq!(path.last().as_str(), "orifice");
/// assert_eq!(path.to_string(), "subsystem/valve/orifice");
/// ```
///
/// ```compile_fail
/// let _ = hrafnix_keys::component_path!("Invalid");
/// ```
///
/// ```compile_fail
/// let _ = hrafnix_keys::component_path!("subsystem", "a_bad");
/// ```
#[macro_export]
macro_rules! component_path {
    ($root:expr $(, $segment:expr)* $(,)?) => {
        const {
            $crate::component_path::ConstComponentPath::new(
                $crate::component_key!($root),
                &[$($crate::component_key!($segment)),*],
            )
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component_key;

    #[test]
    fn constructors_getters_and_conversions() {
        const SINGLE: ConstComponentPath = component_path!("pump");
        const NESTED: ConstComponentPath = component_path!("subsystem", "valve", "orifice");
        const TYPED: ConstComponentPath = ConstComponentPath::new(
            component_key!("subsystem"),
            &[component_key!("valve"), component_key!("orifice")],
        );

        assert_eq!(NESTED, TYPED);
        assert_eq!(SINGLE.root(), component_key!("pump"));
        assert_eq!(SINGLE.segments(), [] as [ConstComponentKey; 0]);
        assert_eq!(SINGLE.last(), component_key!("pump"));
        assert_eq!(format!("{SINGLE}"), "pump");

        assert_eq!(NESTED.root(), component_key!("subsystem"));
        assert_eq!(NESTED.last(), component_key!("orifice"));
        assert_eq!(format!("{NESTED}"), "subsystem/valve/orifice");

        let runtime: ComponentPath = NESTED.into();
        assert_eq!(runtime, ComponentPath::from(&NESTED));
        assert_eq!(
            runtime,
            ComponentPath::new(ComponentKey::new("subsystem".into()).unwrap())
                .with_segment(ComponentKey::new("valve".into()).unwrap())
                .with_segment(ComponentKey::new("orifice".into()).unwrap())
        );
        assert_eq!(runtime.root().as_str(), "subsystem");
        assert_eq!(runtime.last().as_str(), "orifice");
        assert_eq!(
            runtime.root_path(),
            ComponentPath::from(component_key!("subsystem"))
        );
        assert_eq!(format!("{runtime}"), format!("{NESTED}"));

        let tuple_path: ComponentPath = (
            component_key!("subsystem"),
            component_key!("valve"),
            component_key!("orifice"),
        )
            .into();
        assert_eq!(tuple_path, runtime);
        assert_eq!(runtime, &tuple_path);
        assert_eq!(&runtime, tuple_path);
    }

    #[test]
    fn every_segment_contributes_to_identity_ordering_and_hashes() {
        let base = component_path!("alpha", "beta");
        let runtime: ComponentPath = base.into();
        assert_eq!(runtime, base);
        assert_eq!(base, runtime);
        assert_eq!(runtime.partial_cmp(&base), Some(Ordering::Equal));
        assert_eq!(base.partial_cmp(&runtime), Some(Ordering::Equal));

        let mut set = std::collections::HashSet::new();
        set.insert(runtime.clone());
        for other in [
            component_path!("alpha", "beta", "gamma"),
            component_path!("alpha", "gamma"),
            component_path!("beta", "alpha"),
        ] {
            let other_runtime: ComponentPath = other.into();
            assert_ne!(base, other);
            assert_ne!(runtime, other_runtime);
            assert!(base < other);
            assert!(runtime < other);
            assert!(base < other_runtime);
            assert!(runtime < other_runtime);
            assert_ne!(
                runtime.current_blake3_hash(),
                other_runtime.current_blake3_hash()
            );
            assert!(set.insert(other_runtime));
        }
        assert_eq!(set.len(), 4);

        let left: ComponentPath = component_path!("ab", "c").into();
        let right: ComponentPath = component_path!("a", "bc").into();
        assert_ne!(left.current_blake3_hash(), right.current_blake3_hash());
    }

    #[test]
    fn laundering_interns_every_segment_without_changing_identity() {
        let store = SharedStringStore::new();
        let root_interned = store.get("subsystem");
        let seg_interned = store.get("orifice");
        let mut path = ComponentPath::new(ComponentKey::new("subsystem".into()).unwrap())
            .with_segment(ComponentKey::new("orifice".into()).unwrap());
        let original = path.clone();
        let hash = path.current_blake3_hash();

        assert!(!path.root().as_shareable_string().ptr_eq(&root_interned));
        assert!(
            !path.segments()[0]
                .as_shareable_string()
                .ptr_eq(&seg_interned)
        );

        for _ in 0..2 {
            path.launder(&store);
            assert_eq!(path, original);
            assert_eq!(path.current_blake3_hash(), hash);
            assert!(path.root().as_shareable_string().ptr_eq(&root_interned));
            assert!(
                path.segments()[0]
                    .as_shareable_string()
                    .ptr_eq(&seg_interned)
            );
        }
    }
}
