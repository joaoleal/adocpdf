//! Reading what a theme names, inside the project root.

use std::path::Path;

use crate::error::DomainError;
use crate::ports::{SourceStore, ThemeFiles};
use crate::sandbox::{PathResolver, ProjectRoot, SandboxedPath};

/// The files of themes and fonts, as far as the project root allows.
///
/// A path is judged by where it resolves, as every other path is: one that
/// leaves the root is refused before anything of it is read, and the refusal
/// does not say whether something is there.
pub struct ConfinedThemeFiles<'a> {
    root: &'a ProjectRoot,
    resolver: &'a dyn PathResolver,
    sources: &'a dyn SourceStore,
}

impl std::fmt::Debug for ConfinedThemeFiles<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConfinedThemeFiles")
            .field("root", &self.root)
            .finish_non_exhaustive()
    }
}

impl<'a> ConfinedThemeFiles<'a> {
    /// The files inside `root`.
    #[must_use]
    pub fn new(
        root: &'a ProjectRoot,
        resolver: &'a dyn PathResolver,
        sources: &'a dyn SourceStore,
    ) -> Self {
        Self {
            root,
            resolver,
            sources,
        }
    }
}

impl ThemeFiles for ConfinedThemeFiles<'_> {
    fn read(&self, path: &Path, limit: u64) -> Result<Vec<u8>, DomainError> {
        let path = SandboxedPath::readable(path, self.root, self.resolver)?;
        self.sources.read_bytes(&path, limit)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use super::*;
    use crate::sandbox::ResolutionError;

    /// Resolves what it was told to, under `/project` and elsewhere.
    struct Resolver(BTreeMap<PathBuf, PathBuf>);

    impl PathResolver for Resolver {
        fn resolve(&self, path: &Path) -> Result<PathBuf, ResolutionError> {
            Ok(self
                .0
                .get(path)
                .cloned()
                .unwrap_or_else(|| PathBuf::from("/project").join(path)))
        }

        fn is_directory(&self, path: &Path) -> bool {
            path == Path::new("/project")
        }

        fn is_special(&self, path: &Path) -> bool {
            path.ends_with("pipe.yml")
        }
    }

    /// Holds files by where they are, and counts what was read.
    struct Store {
        files: BTreeMap<PathBuf, Vec<u8>>,
        reads: std::cell::Cell<usize>,
    }

    impl SourceStore for Store {
        fn read(&self, _path: &SandboxedPath) -> Result<String, DomainError> {
            unreachable!("themes are read as bytes")
        }

        fn read_bytes(&self, path: &SandboxedPath, limit: u64) -> Result<Vec<u8>, DomainError> {
            self.reads.set(self.reads.get() + 1);
            let bytes =
                self.files
                    .get(path.as_path())
                    .ok_or_else(|| DomainError::InputNotFound {
                        path: path.as_requested().to_owned(),
                    })?;
            if bytes.len() as u64 > limit {
                return Err(DomainError::TooLarge {
                    path: path.as_requested().to_owned(),
                    limit,
                });
            }
            Ok(bytes.clone())
        }

        fn write(&self, _path: &SandboxedPath, _bytes: &[u8]) -> Result<(), DomainError> {
            unreachable!("themes are only read")
        }
    }

    fn read(path: &str, limit: u64) -> (Result<Vec<u8>, DomainError>, usize) {
        let resolver = Resolver(BTreeMap::from([
            (PathBuf::from("../secret.yml"), PathBuf::from("/secret.yml")),
            (PathBuf::from("link.ttf"), PathBuf::from("/etc/font.ttf")),
        ]));
        let store = Store {
            files: BTreeMap::from([
                (PathBuf::from("/project/my-theme.yml"), b"base: {}".to_vec()),
                (PathBuf::from("/secret.yml"), b"secret".to_vec()),
                (PathBuf::from("/etc/font.ttf"), b"font".to_vec()),
            ]),
            reads: std::cell::Cell::new(0),
        };
        let root = ProjectRoot::new(Path::new("/project"), &resolver).unwrap();
        let files = ConfinedThemeFiles::new(&root, &resolver, &store);
        let result = files.read(Path::new(path), limit);
        (result, store.reads.get())
    }

    #[test]
    fn a_file_inside_the_root_is_read() {
        assert_eq!(read("my-theme.yml", 100).0, Ok(b"base: {}".to_vec()));
    }

    #[test]
    fn a_file_outside_the_root_is_refused_before_it_is_read() {
        for path in ["../secret.yml", "link.ttf"] {
            let (result, reads) = read(path, 100);

            assert!(
                matches!(result, Err(DomainError::PathOutsideRoot { .. })),
                "{path}: {result:?}"
            );
            assert_eq!(reads, 0, "{path}");
        }
    }

    #[test]
    fn something_that_is_not_a_regular_file_is_refused_before_it_is_read() {
        let (result, reads) = read("pipe.yml", 100);

        assert!(
            matches!(result, Err(DomainError::InputUnreadable { .. })),
            "{result:?}"
        );
        assert_eq!(reads, 0);
    }

    #[test]
    fn a_missing_file_is_not_found() {
        assert!(matches!(
            read("nope-theme.yml", 100).0,
            Err(DomainError::InputNotFound { .. })
        ));
    }

    #[test]
    fn a_file_over_the_limit_is_refused() {
        assert!(matches!(
            read("my-theme.yml", 3).0,
            Err(DomainError::TooLarge { limit: 3, .. })
        ));
    }
}
