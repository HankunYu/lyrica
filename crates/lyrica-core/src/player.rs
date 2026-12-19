use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Information about the currently playing track.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Track {
    /// Unique identifier (e.g. MPRIS trackid).
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration: Option<Duration>,
}

/// Playback status of the music player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlaybackStatus {
    Playing,
    Paused,
    Stopped,
}

/// Full snapshot of the player's current state.
#[derive(Debug, Clone)]
pub struct PlayerState {
    pub status: PlaybackStatus,
    pub position: Duration,
    pub track: Option<Track>,
    /// Name of the player application (e.g. "Spotify", "Firefox").
    pub player_name: String,
}

/// Events emitted by a player backend.
#[derive(Debug, Clone)]
pub enum PlayerEvent {
    TrackChanged(Track),
    PlaybackStateChanged(PlaybackStatus),
    /// Emitted when the user seeks to a new position.
    Seeked(Duration),
    /// Player application was closed.
    PlayerQuit,
}

/// A playback control request for a player backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerCommand {
    /// Toggle play/pause.
    PlayPause,
    /// Start playback.
    Play,
    /// Pause playback.
    Pause,
    /// Stop playback.
    Stop,
    /// Skip to the next track.
    Next,
    /// Skip to the previous track.
    Previous,
    /// Seek to an absolute position.
    SeekTo(Duration),
}

/// Trait for player backends to implement.
#[async_trait::async_trait]
pub trait PlayerBackend: Send + Sync {
    /// Start listening for events. Returns a receiver for player events.
    async fn subscribe(&self) -> anyhow::Result<tokio::sync::mpsc::Receiver<PlayerEvent>>;

    /// Get the current player state snapshot.
    async fn current_state(&self) -> anyhow::Result<PlayerState>;

    /// Get the estimated current playback position (interpolated).
    async fn position(&self) -> anyhow::Result<Duration>;

    // --- Playback control ---

    /// Toggle play/pause.
    async fn play_pause(&self) -> anyhow::Result<()>;

    /// Start playback.
    async fn play(&self) -> anyhow::Result<()>;

    /// Pause playback.
    async fn pause(&self) -> anyhow::Result<()>;

    /// Stop playback.
    async fn stop(&self) -> anyhow::Result<()>;

    /// Skip to the next track.
    async fn next(&self) -> anyhow::Result<()>;

    /// Skip to the previous track.
    async fn previous(&self) -> anyhow::Result<()>;

    /// Seek to an absolute position.
    async fn seek_to(&self, position: Duration) -> anyhow::Result<()>;

    /// Run a playback control request.
    async fn execute(&self, command: PlayerCommand) -> anyhow::Result<()> {
        match command {
            PlayerCommand::PlayPause => self.play_pause().await,
            PlayerCommand::Play => self.play().await,
            PlayerCommand::Pause => self.pause().await,
            PlayerCommand::Stop => self.stop().await,
            PlayerCommand::Next => self.next().await,
            PlayerCommand::Previous => self.previous().await,
            PlayerCommand::SeekTo(position) => self.seek_to(position).await,
        }
    }
}
