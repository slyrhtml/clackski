//! The window: a frosted command palette, plus the menu bar item.

use crate::{
    config::{self, Settings},
    dock,
    engine::Engine,
    glass, keyboard, login,
    menu::{self, Action, Item, Page, Section},
    sounds::{self, SwitchInfo},
    tray::Tray,
    update,
    widgets::{self, ACCENT, GREEN, Icon, TEXT, medium, muted, regular, white},
};
use eframe::egui::{
    self, CornerRadius, Key, Modifiers, Rect, Sense, Ui, UiBuilder, WidgetInfo, WidgetType, pos2,
    vec2,
};
use std::{sync::Arc, time::Duration};

const SIZE: [f32; 2] = [640.0, 656.0];
const HEADER: f32 = 62.0;
const FOOTER: f32 = 62.0;
const ROW: f32 = 44.0;
/// How strongly whatever is behind the window is blurred.
const BLUR_RADIUS: i64 = 50;

pub fn run(engine: Arc<Engine>, hidden: bool) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Clackski")
            .with_inner_size(SIZE)
            .with_resizable(false)
            .with_decorations(false)
            .with_transparent(true)
            // Empty, so the Dock shows the icon from the app bundle.
            .with_icon(egui::IconData::default())
            .with_active(!hidden),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Clackski",
        options,
        Box::new(move |cc| {
            widgets::install(&cc.egui_ctx);
            if let Err(e) = glass::install(cc, BLUR_RADIUS) {
                eprintln!("clackski: no background blur: {e}");
            }
            let ctx = cc.egui_ctx.clone();
            if let Err(e) = dock::on_reopen(move || {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                ctx.request_repaint();
            }) {
                eprintln!("clackski: the Dock icon can't reopen the window: {e}");
            }
            let ctx = cc.egui_ctx.clone();
            engine.on_change(move || ctx.request_repaint());
            let ctx = cc.egui_ctx.clone();
            update::start(engine.clone(), move || ctx.request_repaint());
            let switches = sounds::list();
            let tray = Tray::new(&engine, &switches, &cc.egui_ctx)
                .inspect_err(|e| eprintln!("clackski: no menu bar item: {e}"))
                .ok();
            Ok(Box::new(App {
                // Without a menu bar item a hidden window couldn't be reopened.
                hide_on_start: hidden && tray.is_some(),
                grain: widgets::grain(&cc.egui_ctx),
                engine,
                switches,
                tray,
                login: login::is_enabled(),
                page: Page::Home,
                query: String::new(),
                searching: false,
                selected: 0,
                scroll_to_selected: false,
                card_open: false,
                update_rect: Rect::NOTHING,
                card_selected: 0,
                announced: String::new(),
                focused: false,
            }))
        }),
    )
}

struct App {
    engine: Arc<Engine>,
    switches: Vec<SwitchInfo>,
    tray: Option<Tray>,
    hide_on_start: bool,
    grain: egui::TextureHandle,
    login: bool,
    page: Page,
    /// The search box. Never saved.
    query: String,
    /// Whether the search box is open; otherwise it is just a button.
    searching: bool,
    /// Index of the highlighted row, counting across sections.
    selected: usize,
    scroll_to_selected: bool,
    /// Whether the update card is showing.
    card_open: bool,
    /// Where the update button was drawn.
    update_rect: Rect,
    /// Highlighted row of the update window.
    card_selected: usize,
    /// The version the card has already popped up for.
    announced: String,
    focused: bool,
}

/// What a row of the update window does.
#[derive(Clone, Copy)]
enum Choice {
    /// Install what was found, or check again.
    Update,
    Notes,
    Later,
}

/// The update window's title and rows. A row without a choice only informs.
fn update_rows(status: &update::Status) -> (&'static str, Vec<UpdateRow>) {
    use update::Status;
    let row = |icon, label, tag: &str, choice| UpdateRow {
        icon,
        label,
        tag: tag.into(),
        choice,
    };
    let current = env!("CARGO_PKG_VERSION");
    let again = Some(Choice::Update);
    let rows = match status {
        Status::Idle | Status::Checking => vec![row(Icon::Reset, "Checking…", current, None)],
        Status::UpToDate => vec![row(Icon::Reset, "Up to date", current, again)],
        Status::CheckFailed => vec![row(Icon::Reset, "Couldn't check", "Retry", again)],
        Status::Available(version) => vec![
            row(Icon::Update, "Update and restart", version, again),
            row(Icon::Folder, "What's new", "›", Some(Choice::Notes)),
            row(Icon::Clock, "Later", "", Some(Choice::Later)),
        ],
        Status::Downloading(percent) => vec![row(
            Icon::Update,
            "Downloading",
            &format!("{percent}%"),
            None,
        )],
        Status::Installing => vec![row(Icon::Update, "Installing…", "", None)],
        Status::Failed(_) => vec![row(Icon::Reset, "Update failed", "Retry", again)],
    };
    let title = if status.pending() {
        "Update available"
    } else {
        "Updates"
    };
    (title, rows)
}

struct UpdateRow {
    icon: Icon,
    label: &'static str,
    tag: String,
    choice: Option<Choice>,
}

/// What a frame's input asked for, applied after drawing.
#[derive(Default)]
struct Outcome {
    preview: bool,
    go: Option<Page>,
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    /// Runs even while the window is hidden.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if std::mem::take(&mut self.hide_on_start) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        // Closing the window keeps the app running in the menu bar.
        if self.tray.is_some() && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        if let Some(tray) = &self.tray {
            tray.sync(&self.engine.settings());
        }
        let focused = ctx.input(|i| i.viewport().focused) == Some(true);
        if focused && !self.focused && self.engine.settings().auto_update_check {
            update::check_if_stale();
        }
        self.focused = focused;
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let listening = keyboard::is_listening();
        // So the permission row clears on its own.
        if !listening {
            ui.ctx().request_repaint_after(Duration::from_secs(1));
        }
        let before = self.engine.settings();
        let mut s = before.clone();
        let mut out = Outcome::default();
        let status = update::status();
        // A new release announces itself once, unless already put off.
        if let update::Status::Available(version) = &status
            && *version != self.announced
            && *version != s.dismissed_update
        {
            self.announced = version.clone();
            self.card_open = true;
            self.card_selected = 0;
        }
        let sections = menu::sections(
            self.page,
            &self.query,
            &s,
            &self.switches,
            listening,
            &status,
        );
        let count: usize = sections.iter().map(|s| s.items.len()).sum();
        self.selected = self.selected.min(count.saturating_sub(1));
        let selected_action = sections
            .iter()
            .flat_map(|s| &s.items)
            .nth(self.selected)
            .map(|i| i.action.clone());

        self.keys(ui, &mut s, count, selected_action.as_ref(), &mut out);

        let panel = ui.max_rect();
        widgets::glass_background(ui.painter(), panel, &self.grain);
        let (top, bottom) = (panel.top() + HEADER, panel.bottom() - FOOTER);
        widgets::divider(ui.painter(), panel, top);
        widgets::divider(ui.painter(), panel, bottom);

        self.header(ui, Rect::from_min_max(panel.min, pos2(panel.right(), top)));
        let body = Rect::from_min_max(pos2(panel.left(), top + 1.0), pos2(panel.right(), bottom));
        ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
            ui.set_clip_rect(body);
            egui::ScrollArea::vertical()
                .id_salt((self.page.title(), self.query.is_empty()))
                .auto_shrink(false)
                .show(ui, |ui| self.list(ui, &sections, &mut s, &mut out));
        });
        let footer = Rect::from_min_max(pos2(panel.left(), bottom), panel.max);
        let on_slider = matches!(selected_action, Some(Action::Slide(_)));
        self.footer(ui, footer, on_slider);
        if self.card_open {
            self.update_card(ui, pos2(panel.right() - 16.0, top - 6.0), &status, &mut s);
        }

        // Only write when something here changed, so this never overwrites a
        // change that came from the menu bar or the file.
        if s != before {
            self.engine.update(|current| *current = s);
        }
        if let Some(page) = out.go {
            self.open(page);
            ui.ctx().request_repaint();
        }
        // After saving, so the preview uses the new choice.
        if out.preview {
            self.engine.preview();
        }
    }
}

impl App {
    fn open(&mut self, page: Page) {
        self.page = page;
        self.close_search();
        self.scroll_to_selected = true;
    }

    fn close_search(&mut self) {
        self.searching = false;
        self.query.clear();
        self.selected = 0;
    }

    /// Keyboard navigation. Keys used here never reach the search box.
    fn keys(
        &mut self,
        ui: &Ui,
        s: &mut Settings,
        count: usize,
        selected: Option<&Action>,
        out: &mut Outcome,
    ) {
        let pressed = |m, k| ui.input_mut(|i| i.consume_key(m, k));
        let plain = |k| pressed(Modifiers::NONE, k);
        if self.card_open {
            let status = update::status();
            let rows = update_rows(&status).1;
            if plain(Key::ArrowDown) {
                self.card_selected = (self.card_selected + 1) % rows.len();
            }
            if plain(Key::ArrowUp) {
                self.card_selected = (self.card_selected + rows.len() - 1) % rows.len();
            }
            if plain(Key::Enter)
                && let Some(choice) = rows.get(self.card_selected).and_then(|r| r.choice)
            {
                self.choose(choice, &status, s);
            }
            if plain(Key::Escape) {
                self.card_open = false;
            }
            return;
        }
        if count > 0 {
            if plain(Key::ArrowDown) {
                self.selected = (self.selected + 1) % count;
                self.scroll_to_selected = true;
            }
            if plain(Key::ArrowUp) {
                self.selected = (self.selected + count - 1) % count;
                self.scroll_to_selected = true;
            }
        }
        if let Some(action) = selected {
            if plain(Key::Enter) {
                self.activate(ui, action, s, out);
            }
            if let Action::Slide(level) = action {
                let (min, max, step) = level.range();
                let value = level.get(s);
                if plain(Key::ArrowLeft) {
                    *value = (*value - step).max(min);
                }
                if plain(Key::ArrowRight) {
                    *value = (*value + step).min(max);
                }
            }
        }
        // With nothing typed, left and delete go back up.
        if self.query.is_empty()
            && self.page != Page::Home
            && (plain(Key::ArrowLeft) || plain(Key::Backspace))
        {
            out.go = Some(Page::Home);
        }
        if plain(Key::Tab) {
            out.preview = true;
        }
        if pressed(Modifiers::COMMAND, Key::Slash) {
            self.searching = true;
        }
        let close = pressed(Modifiers::COMMAND, Key::W);
        if plain(Key::Escape) {
            if self.searching {
                self.close_search();
            } else if self.page != Page::Home {
                out.go = Some(Page::Home);
            } else {
                self.hide(ui);
            }
        }
        if close {
            self.hide(ui);
        }
    }

    fn hide(&self, ui: &Ui) {
        if self.tray.is_some() {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
    }

    fn activate(&mut self, ui: &Ui, action: &Action, s: &mut Settings, out: &mut Outcome) {
        match action {
            Action::Permission => open_with_system(
                "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent",
            ),
            Action::Switch(id) => {
                s.switch = id.clone();
                out.preview = true;
            }
            Action::Go(page) => out.go = Some(*page),
            Action::Toggle(flag) => {
                let value = flag.get(s);
                *value = !*value;
            }
            Action::Slide(_) => {}
            Action::Tone(tone) => {
                s.tone = *tone;
                out.preview = true;
            }
            Action::Credits => open_credits(),
            Action::Update => update::activate(),
            Action::ReleaseNotes => update::open_release_notes(),
            Action::Login => {
                if let Err(e) = login::set_enabled(!self.login) {
                    eprintln!("clackski: {e}");
                }
                self.login = login::is_enabled();
            }
            Action::Preview => out.preview = true,
            Action::OpenFolder => open_with_system(&config::data_dir().to_string_lossy()),
            Action::Reset => *s = Settings::default(),
            Action::Quit => {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Visible(false));
                std::process::exit(0);
            }
        }
    }

    /// The search button, which opens into a field when clicked.
    fn header(&mut self, ui: &mut Ui, rect: Rect) {
        drag_window(ui, rect, "header");
        let y = rect.center().y;

        let button = Rect::from_center_size(pos2(rect.left() + 28.0, y), vec2(32.0, 32.0));
        let response = ui
            .interact(button, ui.id().with("search-button"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(if self.searching {
                "Close search"
            } else {
                "Search (⌘ /)"
            });
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::Button, true, self.searching, "Search")
        });
        if response.clicked() {
            if self.searching {
                self.close_search();
            } else {
                self.searching = true;
            }
        }
        let fill = if response.hovered() {
            30
        } else if self.searching {
            0
        } else {
            16
        };
        ui.painter()
            .rect_filled(button, CornerRadius::same(9), white(fill));
        let color = if response.hovered() { TEXT } else { muted() };
        widgets::icon(ui.painter(), button.center(), Icon::Search, color);

        // How far the field has opened, from 0 to 1.
        let open =
            ui.ctx()
                .animate_bool_with_time(ui.id().with("search-open"), self.searching, 0.15);
        let mut left = button.right() + 8.0;
        // Breadcrumb for sub-pages.
        if self.page != Page::Home && self.query.is_empty() {
            let text = ui
                .painter()
                .layout_no_wrap(self.page.title().into(), medium(12.5), TEXT);
            let width = text.size().x + 16.0;
            let tag = Rect::from_min_size(pos2(left, y - 12.0), vec2(width, 24.0));
            ui.painter()
                .rect_filled(tag, CornerRadius::same(7), white(22));
            ui.painter()
                .galley(tag.center() - text.size() / 2.0, text, TEXT);
            left = tag.right() + 8.0;
        }

        let hint = widgets::badge(ui.painter(), rect.right() - 16.0, y, "⌘ /", muted());
        self.update_button(ui, pos2(hint - 22.0, y));
        if !self.searching {
            return;
        }
        let right = egui::lerp(left + 24.0..=rect.right() - 130.0, open);
        let field = Rect::from_min_max(pos2(left, y - 12.0), pos2(right, y + 12.0));
        let response = ui.put(
            field,
            egui::TextEdit::singleline(&mut self.query)
                .id_salt("search")
                .hint_text(egui::RichText::new("Type a command or search").font(regular(16.0)))
                .font(regular(16.0))
                .text_color(TEXT)
                .frame(egui::Frame::NONE)
                .lock_focus(true),
        );
        response.request_focus();
        if response.changed() {
            self.selected = 0;
            self.scroll_to_selected = true;
        }
    }

    /// Gray while up to date, green once there is something newer.
    fn update_button(&mut self, ui: &mut Ui, center: egui::Pos2) {
        let status = update::status();
        let button = Rect::from_center_size(center, vec2(32.0, 32.0));
        self.update_rect = button;
        let response = ui
            .interact(button, ui.id().with("update-button"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, status.label()));
        if response.clicked() {
            self.card_open = !self.card_open;
            self.card_selected = 0;
            // Opening it is asking, so look now.
            if self.card_open && !status.pending() {
                update::activate();
            }
        }
        // Dressed like the search button across from it.
        let fill = if response.hovered() {
            30
        } else if self.card_open {
            0
        } else {
            16
        };
        ui.painter()
            .rect_filled(button, CornerRadius::same(9), white(fill));
        let color = match status.pending() {
            true => GREEN,
            false if response.hovered() => TEXT,
            false => muted(),
        };
        widgets::icon(ui.painter(), center, Icon::Update, color);
    }

    fn choose(&mut self, choice: Choice, status: &update::Status, s: &mut Settings) {
        match choice {
            Choice::Update => update::activate(),
            Choice::Notes => update::open_release_notes(),
            Choice::Later => {
                if let update::Status::Available(version) = status {
                    s.dismissed_update = version.clone();
                }
                self.card_open = false;
            }
        }
    }

    /// A small palette under the update button. `corner` is its top right.
    fn update_card(
        &mut self,
        ui: &Ui,
        corner: egui::Pos2,
        status: &update::Status,
        s: &mut Settings,
    ) {
        const WIDTH: f32 = 300.0;
        const TITLE: f32 = 34.0;
        let (title, rows) = update_rows(status);
        self.card_selected = self.card_selected.min(rows.len() - 1);
        let downloading = match status {
            update::Status::Downloading(percent) => Some(f32::from(*percent) / 100.0),
            _ => None,
        };
        let extra = if downloading.is_some() { 14.0 } else { 0.0 };
        let size = vec2(WIDTH, TITLE + rows.len() as f32 * ROW + extra + 8.0);
        let area = egui::Area::new(ui.id().with("update-card"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(corner.x - WIDTH, corner.y))
            .show(ui.ctx(), |ui| {
                // Takes the clicks, so rows underneath don't.
                let (card, _) = ui.allocate_exact_size(size, Sense::click());
                let painter = ui.painter().clone();
                widgets::popover(&painter, card, &self.grain);
                painter.text(
                    pos2(card.left() + 18.0, card.top() + TITLE / 2.0 + 2.0),
                    egui::Align2::LEFT_CENTER,
                    title,
                    medium(13.5),
                    white(165),
                );
                for (index, row) in rows.iter().enumerate() {
                    let rect = Rect::from_min_size(
                        pos2(card.left(), card.top() + TITLE + index as f32 * ROW),
                        vec2(WIDTH, ROW),
                    );
                    if let Some(choice) = row.choice {
                        let response = ui
                            .interact(rect, ui.id().with(index), Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        response.widget_info(|| {
                            WidgetInfo::labeled(WidgetType::Button, true, row.label)
                        });
                        if response.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
                        {
                            self.card_selected = index;
                        }
                        if self.card_selected == index {
                            let highlight = rect.shrink2(vec2(8.0, 1.0));
                            painter.rect_filled(highlight, CornerRadius::same(9), white(24));
                        }
                        if response.clicked() {
                            self.choose(choice, status, s);
                        }
                    }
                    let y = rect.center().y;
                    widgets::icon(&painter, pos2(rect.left() + 28.0, y), row.icon, muted());
                    painter.text(
                        pos2(rect.left() + 48.0, y),
                        egui::Align2::LEFT_CENTER,
                        row.label,
                        medium(14.5),
                        TEXT,
                    );
                    if !row.tag.is_empty() {
                        widgets::badge(&painter, rect.right() - 20.0, y, &row.tag, white(170));
                    }
                }
                if let Some(done) = downloading {
                    // The same track as the sliders.
                    let track = Rect::from_min_size(
                        pos2(card.left() + 18.0, card.bottom() - 16.0),
                        vec2(WIDTH - 36.0, 4.0),
                    );
                    painter.rect_filled(track, CornerRadius::same(2), white(30));
                    let mut filled = track;
                    filled.set_width(track.width() * done);
                    painter.rect_filled(filled, CornerRadius::same(2), white(165));
                }
            });
        // A click anywhere else puts it away. The button handles its own.
        let pressed = ui.input(|i| {
            i.pointer
                .any_pressed()
                .then(|| i.pointer.interact_pos())
                .flatten()
        });
        if pressed.is_some_and(|p| !area.response.rect.contains(p) && !self.update_rect.contains(p))
        {
            self.card_open = false;
        }
    }

    fn list(&mut self, ui: &mut Ui, sections: &[Section], s: &mut Settings, out: &mut Outcome) {
        let mut index = 0;
        ui.add_space(8.0);
        if sections.is_empty() {
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "No results",
                regular(14.0),
                muted(),
            );
        }
        for (n, section) in sections.iter().enumerate() {
            if n > 0 {
                // A rule between untitled groups, breathing room otherwise.
                let (gap, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 17.0), Sense::hover());
                widgets::divider(ui.painter(), gap, gap.center().y);
            }
            if let Some(title) = &section.title {
                let (rect, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
                ui.painter().text(
                    pos2(rect.left() + 18.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    title,
                    medium(13.5),
                    white(165),
                );
                if section.clearable {
                    let hit = Rect::from_min_max(
                        pos2(rect.right() - 66.0, rect.top()),
                        pos2(rect.right() - 8.0, rect.bottom()),
                    );
                    let clear = ui
                        .interact(hit, ui.id().with("clear"), Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    ui.painter().text(
                        pos2(rect.right() - 20.0, rect.center().y),
                        egui::Align2::RIGHT_CENTER,
                        "Clear",
                        medium(13.5),
                        if clear.hovered() { TEXT } else { white(165) },
                    );
                    if clear.clicked() {
                        s.recent.clear();
                    }
                }
            }
            for item in &section.items {
                self.row(ui, item, index, s, out);
                index += 1;
            }
        }
        ui.add_space(8.0);
        self.scroll_to_selected = false;
    }

    fn row(&mut self, ui: &mut Ui, item: &Item, index: usize, s: &mut Settings, out: &mut Outcome) {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click_and_drag());
        response.widget_info(|| {
            WidgetInfo::selected(
                WidgetType::SelectableLabel,
                true,
                self.selected == index,
                &item.label,
            )
        });
        // Hover only takes over when the mouse actually moves, so it doesn't
        // fight the arrow keys.
        if response.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
            self.selected = index;
        }
        // The update window has the highlight while it is open.
        let selected = self.selected == index && !self.card_open;
        if selected && self.scroll_to_selected {
            ui.scroll_to_rect(rect.expand(4.0), None);
        }
        let highlight = rect.shrink2(vec2(8.0, 1.0));
        if selected {
            ui.painter()
                .rect_filled(highlight, CornerRadius::same(9), white(24));
        }

        let y = rect.center().y;
        let color = if item.action == Action::Permission {
            ACCENT
        } else {
            TEXT
        };
        let icon_color = if item.action == Action::Permission {
            ACCENT
        } else {
            muted()
        };
        widgets::icon(
            ui.painter(),
            pos2(rect.left() + 28.0, y),
            item.icon,
            icon_color,
        );
        ui.painter().text(
            pos2(rect.left() + 48.0, y),
            egui::Align2::LEFT_CENTER,
            &item.label,
            medium(14.5),
            color,
        );

        let right = rect.right() - 20.0;
        let painter = ui.painter().clone();
        match &item.action {
            Action::Switch(id) => {
                let info = self.switches.iter().find(|i| &i.id == id);
                let feel = info.map_or("", |i| i.feel.label());
                let mut x = widgets::badge(&painter, right, y, feel, white(150));
                if *id == s.switch {
                    x = widgets::badge(&painter, x - 8.0, y, "Active", ACCENT);
                }
                let dot = pos2(x - 22.0, y);
                painter.circle_filled(dot, 11.0, white(200));
                painter.circle_filled(dot, 9.0, widgets::stem_color(id));
            }
            Action::Go(page) => {
                let text = match page {
                    Page::Switches => self
                        .switches
                        .iter()
                        .find(|i| i.id == s.switch)
                        .map_or(s.switch.clone(), |i| i.name.clone()),
                    Page::Sound => format!("{}  ›", s.tone.label()),
                    _ => "›".into(),
                };
                widgets::badge(&painter, right, y, &text, white(150));
            }
            Action::Toggle(flag) => on_off(&painter, right, y, *flag.get(s)),
            Action::Login => on_off(&painter, right, y, self.login),
            Action::Slide(level) => {
                let (min, max, _) = level.range();
                let value = level.get(s);
                widgets::badge(&painter, right, y, &level.format(*value), white(170));
                let track =
                    Rect::from_min_max(pos2(right - 232.0, y - 2.0), pos2(right - 68.0, y + 2.0));
                if let Some(p) = response.interact_pointer_pos()
                    && (response.dragged() || response.clicked())
                    && p.x >= track.left() - 10.0
                {
                    let t = ((p.x - track.left()) / track.width()).clamp(0.0, 1.0);
                    *value = egui::lerp(min..=max, t);
                }
                let x = egui::lerp(track.x_range(), (*value - min) / (max - min));
                painter.rect_filled(track, CornerRadius::same(2), white(30));
                let filled = Rect::from_min_max(track.min, pos2(x, track.bottom()));
                painter.rect_filled(filled, CornerRadius::same(2), white(165));
                painter.circle_filled(pos2(x, y), 6.0, TEXT);
            }
            Action::Preview => {
                widgets::badge(&painter, right, y, "tab", white(150));
            }
            Action::Permission => {
                widgets::badge(&painter, right, y, "Required", ACCENT);
            }
            Action::Tone(tone) => {
                if s.tone == *tone {
                    widgets::badge(&painter, right, y, "Active", ACCENT);
                }
            }
            Action::Update => {
                let version = concat!("v", env!("CARGO_PKG_VERSION"));
                widgets::badge(&painter, right, y, version, white(150));
            }
            Action::ReleaseNotes
            | Action::OpenFolder
            | Action::Credits
            | Action::Reset
            | Action::Quit => {}
        }

        if response.clicked() {
            self.selected = index;
            self.activate(ui, &item.action, s, out);
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }

    fn footer(&mut self, ui: &mut Ui, rect: Rect, on_slider: bool) {
        drag_window(ui, rect, "footer");
        let painter = ui.painter();
        let y = rect.center().y;
        let mut x = rect.left() + 18.0;
        let cap = |x: &mut f32, width: f32| {
            let key = Rect::from_min_size(pos2(*x, y - 14.0), vec2(width, 28.0));
            painter.rect_filled(key, CornerRadius::same(8), white(14));
            *x = key.right() + 6.0;
            key.center()
        };
        let word = |x: &mut f32, text: &str| {
            let drawn = painter.text(
                pos2(*x + 4.0, y),
                egui::Align2::LEFT_CENTER,
                text,
                medium(13.5),
                white(135),
            );
            *x = drawn.right() + 18.0;
        };
        let arrow = |x: &mut f32, which| {
            let c = cap(x, 28.0);
            widgets::icon(painter, c, which, white(150));
        };

        arrow(&mut x, Icon::Up);
        arrow(&mut x, Icon::Down);
        word(&mut x, "navigate");
        arrow(&mut x, Icon::Return);
        word(&mut x, "open");
        let c = cap(&mut x, 36.0);
        painter.text(
            c,
            egui::Align2::CENTER_CENTER,
            "esc",
            medium(13.0),
            white(150),
        );
        word(
            &mut x,
            if self.page == Page::Home {
                "close"
            } else {
                "back"
            },
        );
        if on_slider {
            arrow(&mut x, Icon::Left);
            arrow(&mut x, Icon::Right);
            word(&mut x, "adjust");
        } else if self.page != Page::Home {
            arrow(&mut x, Icon::Left);
            word(&mut x, "parent");
        } else {
            let c = cap(&mut x, 36.0);
            painter.text(
                c,
                egui::Align2::CENTER_CENTER,
                "tab",
                medium(13.0),
                white(150),
            );
            word(&mut x, "preview");
        }
    }
}

fn on_off(painter: &egui::Painter, right: f32, y: f32, on: bool) {
    let (text, color) = if on { ("On", TEXT) } else { ("Off", muted()) };
    widgets::badge(painter, right, y, text, color);
}

/// The window has no title bar, so its empty areas move it.
fn drag_window(ui: &Ui, rect: Rect, id: &str) {
    if ui
        .interact(rect, ui.id().with(id), Sense::drag())
        .drag_started()
    {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}

/// Shows the credits file that ships inside the app bundle.
fn open_credits() {
    let bundled = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.parent()?.join("Resources/CREDITS.txt")))
        .filter(|path| path.exists());
    match bundled {
        Some(path) => open_with_system(&path.to_string_lossy()),
        None => eprintln!("clackski: see assets/sounds/CREDITS.txt for sound credits"),
    }
}

fn open_with_system(target: &str) {
    let _ = std::process::Command::new("open").arg(target).spawn();
}
