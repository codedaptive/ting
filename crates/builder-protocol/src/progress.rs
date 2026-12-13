use index::{IndexPhase, IndexProgress};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// `IndexProgress` on the wire: `phase` as its `progress_name` (`scanning`, `parsing`, `storing`, `resolving` or
/// `linking`; any other name does not read), `current` and `total` as they are, and `currentFile` left out of the line
/// when `None`, an absent one reading as `None`. Made from an `IndexProgress` only by the `From` conversions, so the
/// index types need no serde.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildProgress {
    #[serde(serialize_with = "serialize_phase", deserialize_with = "deserialize_phase")]
    pub phase: IndexPhase,
    pub current: usize,
    pub total: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_file: Option<String>,
}

/// Every phase, so a name reads back as the phase whose `progress_name` it is.
const PHASES: [IndexPhase; 5] =
    [IndexPhase::Scanning, IndexPhase::Parsing, IndexPhase::Storing, IndexPhase::Resolving, IndexPhase::Linking];

fn serialize_phase<S: Serializer>(phase: &IndexPhase, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(phase.progress_name())
}

fn deserialize_phase<'de, D: Deserializer<'de>>(deserializer: D) -> Result<IndexPhase, D::Error> {
    let name = String::deserialize(deserializer)?;
    PHASES
        .into_iter()
        .find(|phase| phase.progress_name() == name)
        .ok_or_else(|| serde::de::Error::custom(format!("unknown progress phase {name:?}")))
}

impl From<&IndexProgress> for BuildProgress {
    /// Copies the phase, the counts and the file as they are.
    fn from(progress: &IndexProgress) -> BuildProgress {
        BuildProgress {
            phase: progress.phase,
            current: progress.current,
            total: progress.total,
            current_file: progress.current_file.clone(),
        }
    }
}

impl From<BuildProgress> for IndexProgress {
    /// Moves the phase, the counts and the file back as they are.
    fn from(progress: BuildProgress) -> IndexProgress {
        IndexProgress {
            phase: progress.phase,
            current: progress.current,
            total: progress.total,
            current_file: progress.current_file,
        }
    }
}
