use camino::Utf8PathBuf;

/// An unresolved icon reference, shared by immutable and editable GUI metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Icon {
    /// A file name in a project's `data/icons/` directory, retained without
    /// resolution or filesystem access.
    ///
    /// Resolve it in the project containing the saved file, except for instances
    /// with external package sources, whose icons belong to that package.
    File(Utf8PathBuf),
    /// The icon of the containing instance's built-in source.
    ///
    /// No SVG is saved. If that definition is unavailable, render an unknown icon.
    Builtin,
}
