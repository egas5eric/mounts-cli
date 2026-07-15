use std::fmt;
use std::fs;

use crate::error::MountError;

pub const DEFAULT_TABLE: &str = "/proc/self/mounts";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountEntry {
    pub device: String,
    pub mount_point: String,
    pub fs_type: String,
    pub options: Vec<String>,
}

impl MountEntry {
    pub fn has_option(&self, name: &str) -> bool {
        self.options.iter().any(|option| option == name)
    }
}

impl fmt::Display for MountEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}\t{}\t{}\t{}",
            self.device,
            self.mount_point,
            self.fs_type,
            self.options.join(",")
        )
    }
}

#[derive(Debug, Default, Clone)]
pub struct Filter {
    pub fs_type: Option<String>,
    pub option: Option<String>,
    pub mount_point_prefix: Option<String>,
}

impl Filter {
    pub fn keep(&self, entry: &MountEntry) -> bool {
        if let Some(ref wanted) = self.fs_type {
            if &entry.fs_type != wanted {
                return false;
            }
        }
        if let Some(ref wanted) = self.option {
            if !entry.has_option(wanted) {
                return false;
            }
        }
        if let Some(ref prefix) = self.mount_point_prefix {
            if !entry.mount_point.starts_with(prefix.as_str()) {
                return false;
            }
        }
        true
    }
}

pub fn parse_table(text: &str) -> Result<Vec<MountEntry>, MountError> {
    let mut entries = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 4 {
            return Err(MountError::BadLine {
                line: index + 1,
                reason: format!("expected at least 4 columns, found {}", fields.len()),
            });
        }
        let options = fields[3]
            .split(',')
            .filter(|part| !part.is_empty())
            .map(str::to_string)
            .collect();
        entries.push(MountEntry {
            device: fields[0].to_string(),
            mount_point: fields[1].to_string(),
            fs_type: fields[2].to_string(),
            options,
        });
    }
    Ok(entries)
}

pub fn apply<'a>(entries: &'a [MountEntry], filter: &Filter) -> Vec<&'a MountEntry> {
    entries.iter().filter(|entry| filter.keep(entry)).collect()
}

pub fn load_table(path: &str) -> Result<Vec<MountEntry>, MountError> {
    let text = fs::read_to_string(path).map_err(|err| match err.kind() {
        std::io::ErrorKind::NotFound => MountError::MissingTable(path.to_string()),
        _ => MountError::from(err),
    })?;
    parse_table(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
/dev/sda1 / ext4 rw,relatime 0 0
/dev/sda2 /home ext4 ro,relatime 0 0
tmpfs /run tmpfs rw,nosuid,size=65536k 0 0
# rows starting with a hash are skipped
";

    #[test]
    fn parses_every_column() {
        let entries = parse_table(SAMPLE).unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[1].mount_point, "/home");
        assert_eq!(entries[1].fs_type, "ext4");
        assert!(entries[2].has_option("nosuid"));
    }

    #[test]
    fn rejects_short_rows() {
        let err = parse_table("/dev/sda1 / ext4\n").unwrap_err();
        assert_eq!(err.exit_code(), 3);
    }

    #[test]
    fn filters_combine_with_and() {
        let entries = parse_table(SAMPLE).unwrap();
        let filter = Filter {
            fs_type: Some("ext4".to_string()),
            option: Some("ro".to_string()),
            mount_point_prefix: None,
        };
        let kept = apply(&entries, &filter);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].mount_point, "/home");
    }

    #[test]
    fn prefix_filter_matches_subtree() {
        let entries = parse_table(SAMPLE).unwrap();
        let filter = Filter {
            fs_type: None,
            option: None,
            mount_point_prefix: Some("/h".to_string()),
        };
        let kept = apply(&entries, &filter);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].device, "/dev/sda2");
    }

    #[test]
    fn display_uses_tabs() {
        let entries = parse_table(SAMPLE).unwrap();
        assert_eq!(entries[0].to_string(), "/dev/sda1\t/\text4\trw,relatime");
    }
}
