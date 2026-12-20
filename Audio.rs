use std::{io::Cursor, time::Duration};
use rodio::{source::SineWave, Decoder, OutputStream, OutputStreamHandle, Sink, Source};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BGMKind {
    DarkRoomAmbience,
    TensionDrone,
}

impl BGMKind {
    fn bytes(self) -> &'static [u8] {
        match self {
            BGMKind::DarkRoomAmbience => include_bytes!("assets/bgm/SuspenedDarkAmbient.mp3"),
            BGMKind::TensionDrone => include_bytes!("assets/bgm/DarkDroneAmbient.mp3"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SFXKind {
    CreakyDoor,
    Scratching,
    GlassTapping,
    Heartbeat,
    //UIPop,
    UISelect,
}

impl SFXKind {
    fn bytes(self) -> &'static [u8] {
        match self {
            SFXKind::CreakyDoor => include_bytes!("assets/sfx/CreakingDoor.mp3"),
            SFXKind::Scratching => include_bytes!("assets/sfx/ScratchingOnWall.mp3"),
            SFXKind::GlassTapping => include_bytes!("assets/sfx/TappingOnGlass.mp3"),
            SFXKind::Heartbeat => include_bytes!("assets/sfx/HeartBeatSound.mp3"),
            //SFXKind::UIPop => include_bytes!("assets/sfx/ClickSelection.mp3"),
            SFXKind::UISelect => include_bytes!("assets/sfx/UISelection.mp3"),
        }
    }
    fn max_duration(self) -> Duration {
        let ms = match self {
            SFXKind::CreakyDoor => 2500,
            SFXKind::Scratching => 2000,
            SFXKind::GlassTapping => 1800,
            SFXKind::Heartbeat => 1500,
            //SFXKind::UIPop |
            SFXKind::UISelect => 1000,
        };
        Duration::from_millis(ms)
    }

    pub fn shake_profile(self) -> Option<(f32, f32)> {
        match self {
            SFXKind::CreakyDoor => Some((10.0, 0.45)),
            SFXKind::Scratching => Some((6.0, 0.30)),
            SFXKind::GlassTapping => Some((5.0, 0.22)),
            SFXKind::Heartbeat => Some((3.0, 0.35)),
            //SFXKind::UIPop |
            SFXKind::UISelect => None,
        }
    }
}

pub struct AudioEngine {
    _stream: OutputStream,
    handle: OutputStreamHandle,
    bgm_sink: Sink,
    sfx_sinks: Vec<Sink>,
    current_bgm: Option<BGMKind>,
    pub muted: bool,
    pub master_volume: f32,
    pub bgm_volume: f32,
    pub sfx_volume: f32,
    pub typing_sounds: bool,
}

const DEFAULT_MASTER: f32 = 1.0;
const DEFAULT_BGM: f32 = 0.35;
const DEFAULT_SFX: f32 = 0.8;

impl AudioEngine {
    pub fn new() -> Result<Self, String> {
        let (stream, handle) = OutputStream::try_default()
            .map_err(|e|
                format!("Failed to open audio output stream: {e}"))?;
        let bgm_sink = Sink::try_new(&handle)
            .map_err(|e|
                format!("Failed to create BGM sink: {e}"))?;

        let mut engine = Self {
            _stream: stream,
            handle,
            bgm_sink,
            sfx_sinks: Vec::new(),
            current_bgm: None,
            muted: false,
            master_volume: DEFAULT_MASTER,
            bgm_volume: DEFAULT_BGM,
            sfx_volume: DEFAULT_SFX,
            typing_sounds: true,
        };
        engine.apply_volumes();
        Ok(engine)
    }

    pub fn play_bgm(&mut self, bgm: BGMKind) {
        if self.current_bgm == Some(bgm) {
            return;
        }
        let Ok(source) = Decoder::new(Cursor::new(bgm.bytes())) else {
            return;
        };

        self.bgm_sink.stop();
        self.bgm_sink
            .append(source.repeat_infinite().fade_in(Duration::from_millis(1200)));
        self.current_bgm = Some(bgm);
        self.apply_volumes();
    }

    fn effective_sfx(&self) -> f32 {
        self.master_volume * self.sfx_volume
    }

    pub fn apply_volumes(&mut self) {
        let bgm = if self.muted { 0.0 } else { self.master_volume * self.bgm_volume };
        self.bgm_sink.set_volume(bgm);

        let sfx = if self.muted { 0.0 } else { self.effective_sfx() };
        for sink in &self.sfx_sinks {
            sink.set_volume(sfx);
        }
    }

    pub fn reset_defaults(&mut self) {
        self.master_volume = DEFAULT_MASTER;
        self.bgm_volume = DEFAULT_BGM;
        self.sfx_volume = DEFAULT_SFX;
        self.typing_sounds = true;
        self.muted = false;
        self.apply_volumes();
    }

    pub fn toggle_muted(&mut self) {
        self.muted = !self.muted;
        if self.muted {
            self.stop_sfx();
        }
        self.apply_volumes();
    }

    fn sfx_enabled(&self) -> bool {
        !self.muted && self.effective_sfx() > 0.0
    }

    pub fn play_sfx(&mut self, sfx: SFXKind) {
        self.sfx_sinks.retain(|s| !s.empty());

        if !self.sfx_enabled() {
            return;
        }
        let Ok(source) = Decoder::new(Cursor::new(sfx.bytes())) else {
            return;
        };
        if let Ok(sink) = Sink::try_new(&self.handle) {
            sink.set_volume(self.effective_sfx());
            sink.append(source.take_duration(sfx.max_duration()));
            self.sfx_sinks.push(sink);
        }
    }

    pub fn stop_sfx(&mut self) {
        for sink in self.sfx_sinks.drain(..) {
            sink.stop();
        }
    }

    //TypeWriting Effect
    pub fn play_blip(&self, is_horror: bool) {
        if !self.typing_sounds || !self.sfx_enabled() {
            return;
        }
        let freq = if is_horror { 135.0 } else { 240.0 };
        let source = SineWave::new(freq)
            .take_duration(Duration::from_millis(18))
            .amplify(0.06 * self.effective_sfx());
        let _ = self.handle.play_raw(source);
    }
}