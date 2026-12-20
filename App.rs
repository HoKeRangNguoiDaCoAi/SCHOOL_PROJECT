use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::{self, Color32, FontFamily, Ui};
use eframe::{App, Frame};

use crate::audio::{AudioEngine, BGMKind, SFXKind};
use crate::effects::{story_family, Effects, Typewriter};
use crate::story::{story, Choice, NodeId, Progress, RunState, StoryNode};
use crate::windows;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    Playing,
}

pub struct TypeWriterApp {
    pub nodes: &'static HashMap<NodeId, StoryNode>,
    pub screen: Screen,
    pub show_settings: bool,

    pub run: RunState,
    pub progress: Progress,
    pub typewriter: Typewriter,
    pub fx: Effects,
    pub audio: Option<AudioEngine>,
}

impl Default for TypeWriterApp {
    fn default() -> Self {
        let nodes = story();

        let mut audio = AudioEngine::new().ok();
        if let Some(eng) = audio.as_mut() {
            eng.play_bgm(BGMKind::DarkRoomAmbience);
        }

        Self {
            nodes,
            screen: Screen::Title,
            show_settings: false,
            run: RunState::new(),
            progress: Progress::load(nodes),
            typewriter: Typewriter::new(),
            fx: Effects::new(),
            audio,
        }
    }
}

impl TypeWriterApp {
    pub fn setup_custom_fonts(ctx: &egui::Context) {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "MY FONTS".to_owned(),
            Arc::new(egui::FontData::from_static(include_bytes!(
                "assets/fonts/Inconsolata.ttf"
            ))),
        );
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts.families.entry(family).or_default().insert(0, "MY FONTS".to_owned());
        }
        fonts.families.insert(story_family(), vec!["MY FONTS".to_owned()]);
        ctx.set_fonts(fonts);
    }
    pub fn go_to(&mut self, next: NodeId) {
        match next {
            NodeId::Title => {
                self.screen = Screen::Title;
                self.fx.start_fade();
                if let Some(eng) = self.audio.as_mut() {
                    eng.stop_sfx();
                    eng.play_bgm(BGMKind::DarkRoomAmbience);
                }
            }
            NodeId::Restart => {
                self.screen = Screen::Playing;
                self.run.reset();
                self.fx.reset_heartbeat();
                if let Some(eng) = self.audio.as_mut() {
                    eng.stop_sfx();
                }
                self.enter(NodeId::Start);
            }
            other => self.enter(other),
        }
    }
    fn enter(&mut self, id: NodeId) {
        let target = self.run.enter(id, self.nodes);
        self.typewriter.reset();
        self.fx.start_fade();
        self.trigger_node_effects(target);
    }
    pub fn select(&mut self, choice: Choice) {
        if let Some(eng) = self.audio.as_mut() {
            eng.stop_sfx();
        }
        if let Some(kind) = choice.sfx {
            let muted = self.audio.as_ref().map_or(true, |e| e.muted);
            if let Some(eng) = self.audio.as_mut() {
                eng.play_sfx(kind);
            }
            if !muted {
                if let Some((intensity, duration)) = kind.shake_profile() {
                    self.fx.trigger_shake(intensity, duration);
                }
            }
        }
        self.go_to(choice.next);
    }
    fn trigger_node_effects(&mut self, id: NodeId) {
        let nodes = self.nodes;
        let Some(node) = nodes.get(&id) else {
            return;
        };

        if let Some((intensity, duration)) = node.shake_on_enter {
            self.fx.trigger_shake(intensity, duration);
        }
        if let Some(eng) = self.audio.as_mut() {
            if let Some(bgm) = node.bgm {
                eng.play_bgm(bgm);
            }
            if let Some(sfx) = node.enter_sfx {
                eng.play_sfx(sfx);
            }
        }
        if node.ending.is_some() {
            self.progress.mark_seen(id, nodes);
        }
    }
    fn at_ending(&self) -> bool {
        self.nodes
            .get(&self.run.current)
            .is_some_and(|n| n.ending.is_some())
    }
    fn tick_ambience(&mut self, dt: f32) {
        let active =
            self.screen == Screen::Playing && !self.at_ending() && self.run.is_low_sanity();
        if self.fx.heartbeat_due(dt, active, self.run.sanity) {
            if let Some(eng) = self.audio.as_mut() {
                eng.play_sfx(SFXKind::Heartbeat);
            }
            self.fx.trigger_shake(2.5, 0.25);
        }
    }
}
impl App for TypeWriterApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        let real_dt = ui.input(|i| i.stable_dt);
        let dt = if self.show_settings { 0.0 } else { real_dt };

        let shake_offset = self.fx.shake_offset(dt, ui.ctx());
        self.tick_ambience(dt);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(15, 15, 18))
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ui, |ui| {
                let content_rect = ui.max_rect().translate(shake_offset);
                let mut inner_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(content_rect)
                        .layout(*ui.layout()),
                );

                match self.screen {
                    Screen::Title => windows::title_screen(self, &mut inner_ui),
                    Screen::Playing => windows::game_screen(self, &mut inner_ui, dt),
                }
            });

        windows::settings_window(self, ui.ctx());
        self.fx.draw_fade(ui, real_dt);
    }
}