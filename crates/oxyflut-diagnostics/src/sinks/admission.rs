use crate::error::OxyError;
use crate::sinks::{
    FileDiagnosticSink, LocalDiagnosticDestination, LocalDiagnosticSinkAdmission,
    MachineLocalDiagnosticSink, MemoryDiagnosticSink, capacity_from_nonzero,
};
use std::fs;
use std::num::NonZeroU32;
use std::path::{Component, Path, PathBuf, Prefix};

/// The fixed newline-delimited diagnostic filename created inside an enabled application-local directory.
pub const APPLICATION_LOCAL_DIAGNOSTIC_FILE_NAME: &str = "oxyflut-diagnostics.jsonl";

/// Admits explicitly declared machine-local diagnostic destinations.
///
/// File authorization methods are intentionally explicit. Application and platform integrators must call
/// them only from user-controlled selection or enablement flows. On Linux the admission implementation
/// also inspects `/proc/mounts` and rejects known network filesystem types. On other hosts the structural
/// and canonical-path checks complement the machine-local attestation required from the host integration.
#[derive(Debug, Default)]
pub struct LocalDiagnosticAdmission {
    user_selected_machine_local_file: Option<PathBuf>,
    application_local_directory: Option<PathBuf>,
    memory_buffer_enabled: bool,
}

impl LocalDiagnosticAdmission {
    /// Creates an admission object with every destination disabled.
    pub fn new() -> Self {
        Self::default()
    }

    /// Authorizes one exact user-selected machine-local file after path verification.
    ///
    /// The parent directory must already exist. Existing destination files must be regular files; a
    /// symbolic link is resolved before verification and the resolved local target is retained.
    ///
    /// # Errors
    ///
    /// Returns an error for relative, malformed, nonregular, remote, or unverifiable paths.
    pub fn authorize_user_selected_machine_local_file(
        &mut self,
        path: impl AsRef<Path>,
    ) -> Result<(), OxyError> {
        self.user_selected_machine_local_file = None;
        let verified = verify_machine_local_file(path.as_ref())?;
        self.user_selected_machine_local_file = Some(verified);
        Ok(())
    }

    /// Enables the fixed application-local diagnostic file inside an existing verified directory.
    ///
    /// # Errors
    ///
    /// Returns an error for relative, malformed, non-directory, remote, or unverifiable paths.
    pub fn enable_application_local_file(
        &mut self,
        directory: impl AsRef<Path>,
    ) -> Result<(), OxyError> {
        self.application_local_directory = None;
        let verified = verify_machine_local_directory(directory.as_ref())?;
        self.application_local_directory = Some(verified);
        Ok(())
    }

    /// Enables the bounded in-process memory destination in response to explicit user policy.
    pub fn enable_memory_buffer(&mut self) {
        self.memory_buffer_enabled = true;
    }

    fn open_user_selected_file(
        &self,
        capacity: usize,
    ) -> Result<MachineLocalDiagnosticSink, OxyError> {
        let path = self
            .user_selected_machine_local_file
            .as_ref()
            .ok_or(OxyError::Unsupported)?;
        let verified = verify_machine_local_file(path)?;
        Ok(MachineLocalDiagnosticSink::File(FileDiagnosticSink::open(
            verified, capacity,
        )?))
    }

    fn open_application_file(
        &self,
        capacity: usize,
    ) -> Result<MachineLocalDiagnosticSink, OxyError> {
        let directory = self
            .application_local_directory
            .as_ref()
            .ok_or(OxyError::Unsupported)?;
        let verified_directory = verify_machine_local_directory(directory)?;
        let file = verify_machine_local_file(
            &verified_directory.join(APPLICATION_LOCAL_DIAGNOSTIC_FILE_NAME),
        )?;
        Ok(MachineLocalDiagnosticSink::File(FileDiagnosticSink::open(
            file, capacity,
        )?))
    }
}

impl LocalDiagnosticSinkAdmission for LocalDiagnosticAdmission {
    type Sink = MachineLocalDiagnosticSink;

    fn open_local(
        &mut self,
        destination: LocalDiagnosticDestination,
        max_queued_records: NonZeroU32,
    ) -> Result<Self::Sink, OxyError> {
        let capacity = capacity_from_nonzero(max_queued_records)?;
        match destination {
            LocalDiagnosticDestination::UserSelectedMachineLocalFile => {
                self.open_user_selected_file(capacity)
            }
            LocalDiagnosticDestination::UserEnabledApplicationLocalFile => {
                self.open_application_file(capacity)
            }
            LocalDiagnosticDestination::UserEnabledMemoryBuffer => {
                if self.memory_buffer_enabled {
                    Ok(MachineLocalDiagnosticSink::Memory(
                        MemoryDiagnosticSink::new(capacity),
                    ))
                } else {
                    Err(OxyError::Unsupported)
                }
            }
        }
    }
}

fn verify_machine_local_file(path: &Path) -> Result<PathBuf, OxyError> {
    verify_path_syntax(path)?;
    let file_name = path.file_name().ok_or(OxyError::InvalidInput)?;
    let parent = path.parent().ok_or(OxyError::InvalidInput)?;
    let canonical_parent = canonical_directory(parent)?;
    let candidate = canonical_parent.join(file_name);
    match fs::symlink_metadata(&candidate) {
        Ok(metadata) => {
            let resolved = if metadata.file_type().is_symlink() {
                let resolved = fs::canonicalize(&candidate).map_err(|_| OxyError::Unsupported)?;
                // Canonicalization can change the path syntax class: on Windows a symlink or
                // junction targeting a network share resolves to a UNC or verbatim-UNC path even
                // when the original candidate passed validation. Revalidate the canonical
                // resolved path so those destinations fail closed.
                verify_path_syntax(&resolved)?;
                resolved
            } else {
                candidate
            };
            let metadata = fs::metadata(&resolved).map_err(|_| OxyError::Unsupported)?;
            if !metadata.is_file() {
                return Err(OxyError::InvalidInput);
            }
            verify_machine_local_mount(&resolved)?;
            Ok(resolved)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            verify_machine_local_mount(&canonical_parent)?;
            Ok(candidate)
        }
        Err(_) => Err(OxyError::Unsupported),
    }
}

fn verify_machine_local_directory(path: &Path) -> Result<PathBuf, OxyError> {
    verify_path_syntax(path)?;
    canonical_directory(path)
}

fn canonical_directory(path: &Path) -> Result<PathBuf, OxyError> {
    let canonical = fs::canonicalize(path).map_err(|_| OxyError::Unsupported)?;
    // Revalidate the canonical resolved path: on Windows canonicalization can surface verbatim
    // or UNC prefixes even when the supplied path passed validation, and junction resolution
    // must fail closed for network targets.
    verify_path_syntax(&canonical)?;
    let metadata = fs::metadata(&canonical).map_err(|_| OxyError::Unsupported)?;
    if !metadata.is_dir() {
        return Err(OxyError::InvalidInput);
    }
    verify_machine_local_mount(&canonical)?;
    Ok(canonical)
}

fn verify_path_syntax(path: &Path) -> Result<(), OxyError> {
    if path.as_os_str().is_empty()
        || !path.is_absolute()
        || path.as_os_str().as_encoded_bytes().starts_with(b"//")
    {
        return Err(OxyError::InvalidInput);
    }
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => verify_prefix(prefix.kind())?,
            Component::RootDir => {}
            Component::CurDir => {}
            Component::ParentDir => return Err(OxyError::InvalidInput),
            Component::Normal(_) => {}
        }
    }
    Ok(())
}

fn verify_prefix(prefix: Prefix<'_>) -> Result<(), OxyError> {
    match prefix {
        Prefix::Verbatim(_) => Err(OxyError::Unsupported),
        Prefix::VerbatimUNC(_, _) => Err(OxyError::Unsupported),
        Prefix::VerbatimDisk(_) => Ok(()),
        Prefix::DeviceNS(_) => Err(OxyError::Unsupported),
        Prefix::UNC(_, _) => Err(OxyError::Unsupported),
        Prefix::Disk(_) => Ok(()),
    }
}

#[cfg(target_os = "linux")]
fn verify_machine_local_mount(path: &Path) -> Result<(), OxyError> {
    let mounts = fs::read_to_string("/proc/mounts").map_err(|_| OxyError::Unsupported)?;
    let path_bytes = path.as_os_str().as_encoded_bytes();
    let mut longest_mount: Option<(usize, Vec<u8>)> = None;
    for line in mounts.lines() {
        let mut columns = line.split_whitespace();
        let Some(_device) = columns.next() else {
            return Err(OxyError::Unsupported);
        };
        let Some(mount_point) = columns.next() else {
            return Err(OxyError::Unsupported);
        };
        let Some(filesystem) = columns.next() else {
            return Err(OxyError::Unsupported);
        };
        let Some(mount_bytes) = unescape_mount_point(mount_point.as_bytes()) else {
            return Err(OxyError::Unsupported);
        };
        if path_is_within_mount(path_bytes, &mount_bytes) {
            let replace = match &longest_mount {
                Some((length, _)) => mount_bytes.len() >= *length,
                None => true,
            };
            if replace {
                longest_mount = Some((mount_bytes.len(), filesystem.as_bytes().to_vec()));
            }
        }
    }
    let Some((_, filesystem)) = longest_mount else {
        return Err(OxyError::Unsupported);
    };
    if is_remote_filesystem(&filesystem) {
        return Err(OxyError::Unsupported);
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn verify_machine_local_mount(_path: &Path) -> Result<(), OxyError> {
    Ok(())
}

#[cfg(target_os = "linux")]
fn unescape_mount_point(input: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::with_capacity(input.len());
    let mut index = 0_usize;
    while index < input.len() {
        if input.get(index) == Some(&b'\\')
            && index + 3 < input.len()
            && input[index + 1..index + 4]
                .iter()
                .all(|byte| (b'0'..=b'7').contains(byte))
        {
            let high = u16::from(input[index + 1] - b'0');
            let middle = u16::from(input[index + 2] - b'0');
            let low = u16::from(input[index + 3] - b'0');
            let byte = u8::try_from(high * 64 + middle * 8 + low).ok()?;
            output.push(byte);
            index += 4;
        } else {
            output.push(*input.get(index)?);
            index += 1;
        }
    }
    Some(output)
}

#[cfg(target_os = "linux")]
fn path_is_within_mount(path: &[u8], mount: &[u8]) -> bool {
    if mount == b"/" {
        return path.starts_with(b"/");
    }
    path == mount || (path.starts_with(mount) && path.get(mount.len()) == Some(&b'/'))
}

/// Network and remote-backed filesystem types rejected for machine-local diagnostic destinations.
///
/// The list covers kernel network filesystems and the FUSE front ends used for remote or
/// virtual user-shares, including the KDE and GNOME virtual filesystem gateways whose backing
/// storage is not machine-local.
#[cfg(target_os = "linux")]
const REMOTE_FILESYSTEM_TYPES: &[&[u8]] = &[
    b"nfs",
    b"nfs4",
    b"cifs",
    b"smbfs",
    b"smb3",
    b"sshfs",
    b"fuse.sshfs",
    b"ceph",
    b"glusterfs",
    b"9p",
    b"afs",
    b"ncpfs",
    b"davfs",
    b"fuse.davfs",
    b"fuse.gvfsd-fuse",
    b"fuse.kio-fuse",
];

#[cfg(target_os = "linux")]
fn is_remote_filesystem(filesystem: &[u8]) -> bool {
    REMOTE_FILESYSTEM_TYPES.contains(&filesystem)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    type TestResult = Result<(), String>;

    fn unique_scratch_directory(test_name: &str) -> PathBuf {
        static NEXT_SCRATCH_DIRECTORY: AtomicU64 = AtomicU64::new(1);
        let sequence = NEXT_SCRATCH_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "oxyflut-admission-{test_name}-{}-{sequence}",
            std::process::id()
        ))
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn remote_filesystem_denylist_covers_network_and_virtual_share_types() {
        for remote in REMOTE_FILESYSTEM_TYPES {
            assert!(
                is_remote_filesystem(remote),
                "expected remote filesystem rejection"
            );
        }
        assert!(is_remote_filesystem(b"smb3"));
        assert!(is_remote_filesystem(b"fuse.gvfsd-fuse"));
        assert!(is_remote_filesystem(b"fuse.kio-fuse"));
        for local in [
            &b"ext4"[..],
            b"xfs",
            b"btrfs",
            b"tmpfs",
            b"overlay",
            b"fuse",
        ] {
            assert!(
                !is_remote_filesystem(local),
                "local filesystem must not be rejected"
            );
        }
    }

    #[test]
    fn canonical_directory_revalidation_accepts_ordinary_local_canonical_paths() -> TestResult {
        let scratch = unique_scratch_directory("canonical-revalidation");
        std::fs::create_dir_all(&scratch)
            .map_err(|error| format!("scratch directory setup failed: {error}"))?;
        let canonical = canonical_directory(&scratch)
            .map_err(|error| format!("canonical local directory rejected: {error:?}"))?;
        assert!(
            verify_path_syntax(&canonical).is_ok(),
            "canonical local path failed syntax revalidation"
        );
        std::fs::remove_dir_all(&scratch)
            .map_err(|error| format!("scratch directory cleanup failed: {error}"))?;
        Ok(())
    }
}
