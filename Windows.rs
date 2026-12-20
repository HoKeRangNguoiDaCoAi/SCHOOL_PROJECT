use std::time::Duration;
use eframe::egui::{self, Color32, RichText, Ui};
use crate::app::{Screen, TypeWriterApp};
use crate::audio::SFXKind;
use crate::effects::{frame_jitter, pseudo_hash, story_family, story_text_job};
use crate::story::{Choice, Item, NodeId, StoryNode, LOW_SANITY, MAX_SANITY};
const NUM_KEYS: [egui::Key; 5] = [
    egui::Key::Num1,
    egui::Key::Num2,
    egui::Key::Num3,
    egui::Key::Num4,
    egui::Key::Num5,
];

const GREY: Color32 = Color32::from_rgb(161, 161, 170);
const DARK_GREY: Color32 = Color32::from_rgb(82, 82, 91);
const GREEN: Color32 = Color32::from_rgb(74, 222, 128);
const RED: Color32 = Color32::from_rgb(248, 113, 113);
fn sanity_color(s: i32) -> Color32 {
    if s > 60 {
        GREEN
    } else if s >= LOW_SANITY {
        Color32::from_rgb(250, 204, 21)
    } else {
        RED
    }
}

//Title Screen
pub fn title_screen(app: &mut TypeWriterApp, ui: &mut Ui) {
    let nodes = app.nodes;

    let t = ui.input(|i| i.time);
    let flicker = pseudo_hash((t * 8.0) as usize) % 11 == 0;
    ui.ctx().request_repaint_after(Duration::from_millis(125));
    let title_color = if flicker { RED } else { GREEN };

    ui.vertical_centered(|ui| {
        ui.add_space(24.0);
        ui.label(
            RichText::new("A HORROR STORY")
                .size(44.0)
                .strong()
                .color(title_color),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new("You wake up. You are not alone.")
                .size(16.0)
                .color(GREY),
        );
        ui.add_space(22.0);

        let begin = ui.add(
            egui::Button::new(RichText::new("BEGIN").size(22.0))
                .min_size(egui::vec2(180.0, 44.0)),
        );
        let enter = !app.show_settings && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if begin.clicked() || enter {
            app.go_to(NodeId::Restart);
            return;
        }

        ui.add_space(6.0);
        ui.label(
            RichText::new("[ENTER] begin   [1-5] choose   [SPACE] skip text")
                .size(12.0)
                .color(DARK_GREY),
        );

        ui.add_space(10.0);
        if ui
            .add(
                egui::Button::new(RichText::new("SETTINGS").size(16.0))
                    .min_size(egui::vec2(180.0, 32.0)),
            )
            .clicked()
        {
            app.show_settings = true;
        }

        ui.add_space(24.0);
        ui.label(
            RichText::new(format!(
                "ENDINGS  {}/{}",
                app.progress.seen_count(),
                app.progress.total()
            ))
                .size(14.0)
                .color(GREY),
        );
        ui.add_space(4.0);

        for id in app.progress.order() {
            let Some(e) = nodes[id].ending else { continue };
            if app.progress.is_seen(id) {
                ui.label(RichText::new(format!("[x] {}", e.title)).color(e.kind.color()));
            } else {
                ui.label(RichText::new("[ ] ???").color(DARK_GREY));
            }
        }

        ui.add_space(10.0);
        if ui.small_button("Reset progress").clicked() {
            app.progress.reset(nodes);
        }
    });
}
//Game Screen
pub fn game_screen(app: &mut TypeWriterApp, ui: &mut Ui, dt: f32) {
    let nodes = app.nodes;

    ui.horizontal(|ui| {
        ui.heading("A HORROR STORY");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Settings").clicked() {
                app.show_settings = true;
            }
            if ui.button("Menu").clicked() {
                app.go_to(NodeId::Title);
            }
            if ui.button("Restart").clicked() {
                app.go_to(NodeId::Restart);
            }
        });
    });

    if app.screen != Screen::Playing {
        return;
    }
    let node = &nodes[&app.run.current];

    ui.horizontal(|ui| {
        let ratio = app.run.sanity as f32 / MAX_SANITY as f32;
        ui.add(
            egui::ProgressBar::new(ratio)
                .desired_width(150.0)
                .fill(sanity_color(app.run.sanity))
                .text(format!("SANITY {}", app.run.sanity)),
        );

        ui.separator();
        let held: Vec<&str> = Item::ALL
            .into_iter()
            .filter(|i| app.run.inventory.contains(i))
            .map(Item::name)
            .collect();
        let items_text = if held.is_empty() {
            "Items: none".to_owned()
        } else {
            format!("Items: {}", held.join(", "))
        };
        ui.label(RichText::new(items_text).color(GREY));

        ui.separator();
        ui.label(
            RichText::new(format!(
                "Endings {}/{}",
                app.progress.seen_count(),
                app.progress.total()
            ))
                .color(GREY),
        );
    });

    ui.add_space(10.0);

    story_box(app, node, dt, ui);
    ui.add_space(14.0);

    let total_chars = node.text.chars().count();
    if app.typewriter.time_after_text(total_chars) <= 0.0 {
        return;
    }

    let total = node.choices.len();
    let visible = app.typewriter.visible_choices(total_chars, total);
    let all_visible = visible == total;
    let mut picked: Option<Choice> = None;

    ui.vertical(|ui| {
        for (idx, choice) in node.choices.iter().take(visible).enumerate() {
            let unlocked = choice
                .req
                .map_or(true, |r| r.met(&app.run.inventory, app.run.sanity));

            if !unlocked {
                let hint = choice.req.map(|r| r.hint()).unwrap_or_default();
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("   [{}] {}  ({})", idx + 1, choice.label, hint))
                            .font(egui::FontId::new(18.0, story_family()))
                            .color(DARK_GREY),
                    )
                        .selectable(false),
                );
                continue;
            }

            let hover_id = ui.make_persistent_id(("choice_hover", app.run.current, idx));
            let was_hover: bool = ui.ctx().data(|d| d.get_temp(hover_id).unwrap_or(false));

            let color = if was_hover { RED } else { Color32::WHITE };
            let prefix = if was_hover { "> " } else { ">>" };

            let mut rich = RichText::new(format!("{prefix} [{}] {}", idx + 1, choice.label))
                .font(egui::FontId::new(18.0, story_family()))
                .strong()
                .color(color);
            if was_hover {
                rich = rich.italics().underline();
            }

            let response = ui.add(
                egui::Label::new(rich)
                    .sense(egui::Sense::click())
                    .selectable(false),
            );

            let hovered = response.hovered();
            ui.ctx().data_mut(|d| d.insert_temp(hover_id, hovered));
            if hovered {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }

            let key_hit = !app.show_settings
                && NUM_KEYS
                .get(idx)
                .is_some_and(|k| ui.input(|i| i.key_pressed(*k)));

            if picked.is_none() && (response.clicked() || key_hit) {
                picked = Some(*choice);
            }
        }
    });

    if let Some((secs, fallback)) = node.timer {
        if all_visible && picked.is_none() {
            app.typewriter.choice_clock += dt;
            let left = (1.0 - app.typewriter.choice_clock / secs).clamp(0.0, 1.0);

            ui.add_space(12.0);
            ui.add(
                egui::ProgressBar::new(left)
                    .desired_width(260.0)
                    .desired_height(6.0)
                    .fill(Color32::from_rgb(185, 28, 28)),
            );
            ui.request_repaint();

            if app.typewriter.choice_clock >= secs {
                picked = Some(Choice::new("", fallback).sfx(SFXKind::Scratching));
            }
        }
    }

    if let Some(choice) = picked {
        app.select(choice);
    }
}

fn story_box(app: &mut TypeWriterApp, node: &StoryNode, dt: f32, ui: &mut Ui) {
    let text = node.text;
    let horror = node.is_horror || app.run.is_low_sanity();

    app.typewriter.advance(dt);

    let total_chars = text.chars().count();
    let is_typing = app.typewriter.is_typing(total_chars);
    let visible_count = app.typewriter.visible_count(total_chars);

    if visible_count > app.typewriter.typed_chars {
        if let Some(ch) = text.chars().nth(visible_count - 1) {
            if !ch.is_whitespace() {
                if let Some(eng) = &app.audio {
                    eng.play_blip(horror);
                }
            }
        }
        app.typewriter.typed_chars = visible_count;
    }

    let end = text
        .char_indices()
        .nth(visible_count)
        .map_or(text.len(), |(b, _)| b);
    let visible_text = &text[..end];
    let elapsed = app.typewriter.elapsed;
    let cursor = if (elapsed * 2.0) as u32 % 2 == 0 { "▌" } else { " " };

    let anim_end = app.typewriter.done_time(total_chars)
        + node.choices.len() as f32 * app.typewriter.choice_interval;
    if elapsed < anim_end {
        ui.request_repaint();
    } else if horror {
        ui.ctx().request_repaint_after(Duration::from_millis(33)); 
    } else if !app.fx.is_shaking() {
        ui.ctx().request_repaint_after(Duration::from_millis(500)); 
    }

    let (jx, jy) = frame_jitter(elapsed, horror);
    let border_color = if horror {
        Color32::from_rgb(185, 28, 28)
    } else {
        Color32::from_rgb(39, 39, 42)
    };

    let skip_pressed = !app.show_settings
        && ui.input(|i| i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::Enter));

    let frame_response = egui::Frame::NONE
        .fill(Color32::from_rgb(24, 24, 27))
        .stroke(egui::Stroke::new(1.5, border_color))
        .corner_radius(8.0)
        .inner_margin(14.0)
        .outer_margin(egui::Margin {
            left: (3.0 + jx) as i8,
            top: (3.0 + jy) as i8,
            right: 3,
            bottom: 3,
        })
        .show(ui, |ui| {
            ui.set_min_height(115.0);
            ui.set_width(ui.available_width());

            let mut job = story_text_job(visible_text, cursor, horror, elapsed);
            job.wrap.max_width = ui.available_width();
            ui.label(job);

            if is_typing {
                ui.add_space(8.0);
                ui.label(
                    RichText::new("[Click] or [SPACE]")
                        .size(12.0)
                        .color(Color32::from_rgb(161, 161, 200)),
                );
            } else if let Some(e) = node.ending {
                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!("- ENDING: {} -", e.title))
                        .size(14.0)
                        .color(e.kind.color()),
                );
            }
        });

    let box_clicked = ui
        .interact(
            frame_response.response.rect,
            ui.unique_id().with(("story_box", app.run.current)),
            egui::Sense::click(),
        )
        .clicked();

    if is_typing && (box_clicked || skip_pressed) {
        app.typewriter.skip(total_chars);
        ui.request_repaint();
    }
}
//Settings Menu
pub fn settings_window(app: &mut TypeWriterApp, ctx: &egui::Context) {
    if !app.show_settings {
        return;
    }

    let mut open = true;
    let mut close_clicked = false;

    egui::Window::new("SETTINGS")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.set_min_width(320.0);

            match app.audio.as_mut() {
                None => {
                    ui.label("No audio device found.");
                }
                Some(eng) => {
                    ui.label(RichText::new("AUDIO").strong().color(GREY));
                    ui.add_space(6.0);

                    let mut muted = eng.muted;
                    if ui.checkbox(&mut muted, "Mute all").changed() {
                        eng.toggle_muted();
                    }
                    ui.add_space(6.0);

                    let enabled = !eng.muted;
                    volume_row(ui, "Master", &mut eng.master_volume, enabled);
                    volume_row(ui, "Music", &mut eng.bgm_volume, enabled);
                    volume_row(ui, "Effects", &mut eng.sfx_volume, enabled);

                    ui.add_space(4.0);
                    ui.add_enabled(
                        enabled,
                        egui::Checkbox::new(&mut eng.typing_sounds, "Typing sounds"),
                    );

                    eng.apply_volumes();

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Test sound").clicked() {
                            eng.play_sfx(SFXKind::CreakyDoor);
                        }
                        if ui.button("Reset").clicked() {
                            eng.reset_defaults();
                        }
                    });
                }
            }

            ui.add_space(12.0);
            ui.separator();
            if ui.button("Close").clicked() {
                close_clicked = true;
            }
        });

    if close_clicked || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        open = false;
    }
    app.show_settings = open;
}
fn volume_row(ui: &mut Ui, label: &str, value: &mut f32, enabled: bool) {
    ui.horizontal(|ui| {
        ui.add_sized([70.0, 20.0], egui::Label::new(label));
        ui.add_enabled(
            enabled,
            egui::Slider::new(value, 0.0..=1.0)
                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                .custom_parser(|s| {
                    s.trim()
                        .trim_end_matches('%')
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .map(|v| v / 100.0)
                }),
        );
    });
}