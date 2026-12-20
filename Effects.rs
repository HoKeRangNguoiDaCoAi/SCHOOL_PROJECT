use eframe::egui::{self, text::LayoutJob, Color32, FontFamily, FontId, TextFormat, Ui};
const NORMAL_COLOR: Color32 = Color32::from_rgb(74, 222, 128);
const HORROR_COLOR: Color32 = Color32::from_rgb(248, 113, 113);
pub fn story_family() -> FontFamily {
    FontFamily::Name("Inconsolata".into())
}
// HORROR
pub fn pseudo_hash(seed: usize) -> usize {
    let mut x = (seed as u32)
        .wrapping_mul(747796405)
        .wrapping_add(2891336453);
    x = ((x >> ((x >> 28)
        .wrapping_add(4))) ^ x)
        .wrapping_mul(277803737);
    ((x >> 22) ^ x) as usize
}
pub fn frame_jitter(elapsed: f32, horror: bool) -> (f32, f32) {
    if !horror {
        return (0.0, 0.0);
    }
    let h = pseudo_hash((elapsed * 30.0) as usize);
    ((h % 5) as f32 - 2.0, ((h >> 3) % 5) as f32 - 2.0)
}
pub fn story_text_job(visible_text: &str, cursor: &str, horror: bool, elapsed: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let font_id = FontId::new(24.0, story_family());

    if !horror {
        let fmt = TextFormat { 
            font_id, 
            color: NORMAL_COLOR, 
            ..Default::default() 
        };
        job.append(visible_text, 0.0, fmt.clone());
        job.append(cursor, 0.0, fmt);
        return job;
    }

    const GLITCH: [char; 8] = ['#', '%', '&', '?', '!', '/', 'Ø', '¥'];
    let tick = (elapsed * 24.0) as usize;
    let mut buf = [0u8; 4];

    for (i, ch) in visible_text.chars().enumerate() {
        let (shown, color, spacing, line_h) = if ch.is_whitespace() {
            (ch, HORROR_COLOR, 0.0, None)
        } else {
            let h = pseudo_hash(i.wrapping_add(tick.wrapping_mul(31)));
            let glitched = h % 19 == 0;
            let jitter_y = ((h % 5) as f32 - 2.0) * 1.1;
            (
                if glitched { GLITCH[h % GLITCH.len()] } else { ch },
                if glitched { Color32::WHITE } else { HORROR_COLOR },
                if h % 7 == 0 { 1.0 } else { 0.0 },
                Some(30.0 + jitter_y),
            )
        };
        job.append(
            shown.encode_utf8(&mut buf),
            0.0,
            TextFormat {
                font_id: font_id.clone(),
                color,
                valign: egui::Align::Center,
                extra_letter_spacing: spacing,
                line_height: line_h,
                ..Default::default()
            },
        );
    }
    job.append(
        cursor,
        0.0,
        TextFormat { 
            font_id, 
            color: HORROR_COLOR, 
            ..Default::default() },
    );
    job
}
pub struct Effects {
    shake_timer: f32,
    shake_duration: f32,
    shake_intensity: f32,
    fade: f32,
    heartbeat_clock: f32,
}

impl Effects {
    pub fn new() -> Self {
        Self {
            shake_timer: 0.0,
            shake_duration: 0.0,
            shake_intensity: 0.0,
            fade: 1.0,
            heartbeat_clock: 0.0,
        }
    }
    //Shaking offset
    pub fn trigger_shake(&mut self, intensity: f32, duration: f32) {
        if self.shake_timer <= 0.0 || intensity > self.shake_intensity {
            self.shake_timer = duration;
            self.shake_duration = duration;
            self.shake_intensity = intensity;
        }
    }
    pub fn is_shaking(&self) -> bool {
        self.shake_timer > 0.0
    }
    pub fn shake_offset(&mut self, dt: f32, ctx: &egui::Context) -> egui::Vec2 {
        if self.shake_timer <= 0.0 {
            self.shake_intensity = 0.0;
            return egui::Vec2::ZERO;
        }
        self.shake_timer = (self.shake_timer - dt).max(0.0);

        let progress = self.shake_timer / self.shake_duration.max(f32::EPSILON);
        let amp = self.shake_intensity * progress;
        let phase = (self.shake_duration - self.shake_timer) * 68.0;

        ctx.request_repaint();
        egui::vec2(
            (phase * 1.13).sin() * amp,
            (phase * 1.71 + 0.8).cos() * amp * 0.75,
        )
    }
    //Fading
    pub fn start_fade(&mut self) {
        self.fade = 1.0;
    }
    pub fn draw_fade(&mut self, ui: &Ui, real_dt: f32) {
        if self.fade <= 0.0 {
            return;
        }
        self.fade = (self.fade - real_dt * 2.5).max(0.0);
        let alpha = (self.fade.clamp(0.0, 1.0) * 255.0) as u8;
        ui.painter()
            .rect_filled(
                ui.clip_rect(), 
                0.0, 
                Color32::from_black_alpha(alpha));
        ui.request_repaint();
    }
    //Heartbeat effect
    pub fn reset_heartbeat(&mut self) {
        self.heartbeat_clock = 0.0;
    }
    pub fn heartbeat_due(&mut self, dt: f32, active: bool, sanity: i32) -> bool {
        if !active {
            self.heartbeat_clock = 0.0;
            return false;
        }
        self.heartbeat_clock += dt;
        let period = if sanity < 15 { 1.2 } else { 2.4 };
        if self.heartbeat_clock >= period {
            self.heartbeat_clock = 0.0;
            return true;
        }
        false
    }
}
//TypeWriting Effect
pub struct Typewriter {
    pub elapsed: f32,
    pub chars_per_sec: f32,
    pub choice_interval: f32,
    pub typed_chars: usize,
    pub choice_clock: f32,
}

impl Typewriter {
    pub fn new() -> Self {
        Self {
            elapsed: 0.0,
            chars_per_sec: 16.0,
            choice_interval: 0.30,
            typed_chars: 0,
            choice_clock: 0.0,
        }
    }
    pub fn reset(&mut self) {
        self.elapsed = 0.0;
        self.typed_chars = 0;
        self.choice_clock = 0.0;
    }
    pub fn advance(&mut self, dt: f32) {
        self.elapsed += dt;
    }
    pub fn done_time(&self, total_chars: usize) -> f32 {
        total_chars as f32 / self.chars_per_sec
    }
    pub fn is_typing(&self, total_chars: usize) -> bool {
        self.elapsed < self.done_time(total_chars)
    }
    pub fn visible_count(&self, total_chars: usize) -> usize {
        ((self.elapsed * self.chars_per_sec) as usize).min(total_chars)
    }
    pub fn skip(&mut self, total_chars: usize) {
        self.elapsed = self.done_time(total_chars);
    }
    pub fn time_after_text(&self, total_chars: usize) -> f32 {
        (self.elapsed - self.done_time(total_chars)).max(0.0)
    }
    pub fn visible_choices(&self, total_chars: usize, choice_count: usize) -> usize {
        let after = self.time_after_text(total_chars);
        ((after / self.choice_interval) as usize + 1).min(choice_count)
    }
}