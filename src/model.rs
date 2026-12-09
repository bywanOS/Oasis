use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Source {
    Local { path: String },
    YouTube { video_id: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_sec: f64,
    pub cover_url: Option<String>,
    pub source: Source,
}

impl Track {
    pub fn key(&self) -> String {
        match &self.source {
            Source::Local { path } => format!("local:{path}"),
            Source::YouTube { video_id } => format!("yt:{video_id}"),
        }
    }
    pub fn is_local(&self) -> bool {
        matches!(self.source, Source::Local { .. })
    }
}
