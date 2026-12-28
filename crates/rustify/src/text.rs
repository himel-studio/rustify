use super::*;
use changes::Change;
use menus::Menu;
use rust_glass::{accessibility::Role, context::Cursor, geometry::lerp};
use shell::{PAGE_MIN, RAIL, SLIDE};

pub const SETTINGS: &[appearance::Setting] = &[
    appearance::Setting::switch("ascii-banner", "ASCII banner on Home", true),
    appearance::Setting::switch("player-cover", "Cover art in player", false),
    appearance::Setting::switch("header-covers", "Covers in headers and track lists", false),
];

const NAV_H: f32 = 48.;
const BAR_H: f32 = 96.;
const CHROME_H: f32 = 36.;
const TITLE_GAP: f32 = 8.;
const TITLE_PAD: f32 = 3.;
const MODAL_HALO: f32 = 16.;

const RUSTIFY_BANNER: [&str; 6] = [
    "                         __    _   ____       ",
    "   ____  __  __  _____  / /_  (_) / __/ __  __",
    "  / __/ / / / / / ___/ / __/ / / / /_  / / / /",
    " / /   / /_/ / (__  ) / /_  / / / __/ / /_/ / ",
    "/_/    \\__,_/ /____/  \\__/ /_/ /_/    \\__, /  ",
    "                                     /____/   ",
];

pub(crate) fn bg() -> Color {
    css::active().panel.or(css::active().bg_top).unwrap_or(Color::hex(0x121212))
}

pub(crate) fn border_inactive() -> Color {
    css::active()
        .surface_border
        .filter(|c| c.a >= 0.45)
        .unwrap_or_else(|| bg().lerp(muted_color(), 0.44))
}

pub(crate) fn border_active() -> Color {
    accent_color()
}

pub(crate) fn header_color() -> Color {
    border_inactive()
}

pub(crate) fn highlight() -> Color {
    css::active().button_hover_bg.unwrap_or_else(|| bg().lerp(text_color(), 0.06))
}

pub(crate) fn danger() -> Color {
    DANGER
}

fn frame_border_and_title(
    ctx: &mut Context,
    layer: usize,
    fid: Id,
    a: Rect,
    title: &str,
    active_t: f32,
    presence: f32,
) {
    let border_col = border_inactive().lerp(border_active(), active_t).fade(presence);
    let title_col = header_color().lerp(border_active(), active_t).fade(presence);
    let bg_col = bg().fade(presence);
    let style = TextStyle::new(11.5).weight(Weight::Medium);
    let gap = if a.width() < 90. { 4. } else { TITLE_GAP };
    let pad = if a.width() < 90. { 1. } else { TITLE_PAD };
    let max_title_w = (a.width() - gap * 2. - pad * 2.).max(0.);
    let mut ui = Ui::new(ctx, layer, fid.with("chrome"), a.expand(12.));
    ui.clip = a.expand(12.);
    ui.painter().stroke(a, Corner::Radius(0.), 1., border_col);
    if title.is_empty() || max_title_w < 8. {
        return;
    }
    let short = fitted(&mut ui, title, &style, max_title_w);
    let shown = short.as_ref().map_or(title, |s| s.as_str());
    let laid = ui.layout_text(shown, &style);
    let x = a.left() + gap;
    let y = (a.top() - laid.size.y * 0.5).round();
    let mask = rect(x - pad, a.top() - 2., laid.size.x + pad * 2., 4.);
    let mut p = ui.painter();
    p.fill(mask, Corner::Radius(0.), bg_col);
    p.text(vec2(x.round(), y), &laid, title_col);
}

fn frame_with_halo(
    ctx: &mut Context,
    id: &str,
    a: Rect,
    title: &str,
    order: Order,
    pad: f32,
    always_active: bool,
    suppress_active: bool,
    presence: f32,
    halo: f32,
    body: impl FnOnce(&mut Ui),
) {
    let presence = presence.clamp(0., 1.);
    if presence <= 0.001 || a.width() < 2. || a.height() < 2. {
        return;
    }
    let a = a.snap(ctx.pixels_per_point);
    let fid = Id::new(id);
    let hovered = !suppress_active && ctx.input.pointer.is_some_and(|p| a.contains(p));
    let active_on = always_active || hovered;
    let active_t = ctx.animate_bool(fid.with("active"), active_on, Tuning::SNAP).clamp(0., 1.);
    if order == Order::Content {
        ctx.background().fill(a, Corner::Radius(0.), bg().fade(presence));
        let layer = ctx.layer(fid, Order::Content);
        let inner = a.shrink(pad.max(1.));
        let mut ui = Ui::new(ctx, layer, fid, inner);
        ui.clip = a.shrink(1.);
        ui.opacity = presence;
        ui.spacing = 0.;
        body(&mut ui);
        let chrome_layer = ctx.layer(fid.with("chrome"), Order::Bar);
        frame_border_and_title(ctx, chrome_layer, fid, a, title, active_t, presence);
        return;
    }
    let layer = ctx.layer(fid, order);
    {
        let mut p = ctx.painter(layer, if halo > 0. { a.expand(halo + 2.) } else { a.expand(12.) });
        if halo > 0. {
            p.fill(a.expand(halo), Corner::Radius(0.), bg().fade(presence));
        }
        p.fill(a, Corner::Radius(0.), bg().fade(presence));
    }
    let inner = a.shrink(pad);
    let mut ui = Ui::new(ctx, layer, fid, inner);
    ui.clip = a.shrink(1.);
    ui.opacity = presence;
    ui.spacing = 0.;
    body(&mut ui);
    frame_border_and_title(ctx, layer, fid, a, title, active_t, presence);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn text_frame(
    ctx: &mut Context,
    id: &str,
    a: Rect,
    title: &str,
    order: Order,
    pad: f32,
    always_active: bool,
    suppress_active: bool,
    presence: f32,
    body: impl FnOnce(&mut Ui),
) {
    frame_with_halo(ctx, id, a, title, order, pad, always_active, suppress_active, presence, 0., body);
}

pub(crate) fn modal_frame(
    ctx: &mut Context,
    id: &str,
    a: Rect,
    presence: f32,
    body: impl FnOnce(&mut Ui),
) {
    frame_with_halo(ctx, id, a, tr("Modal"), Order::Popup, 0., true, false, presence, MODAL_HALO, body);
}

fn flat_icon_button(ui: &mut Ui, key: impl std::hash::Hash, a: Rect, glyph: Icon, label: &str, on: bool, idle_alpha: f32) -> bool {
    flat_icon_button_ex(ui, key, a, glyph, label, on, idle_alpha, false)
}

fn flat_icon_button_ex(
    ui: &mut Ui,
    key: impl std::hash::Hash,
    a: Rect,
    glyph: Icon,
    label: &str,
    on: bool,
    idle_alpha: f32,
    bordered: bool,
) -> bool {
    let (r, h) = hit(ui, key, a, label);
    let t = ui.ctx.animate_bool(r.id.with("on"), on, Tuning::SNAP).clamp(0., 1.);
    let focused = ui.ctx.shows_focus(r.id);
    let active = h.max(t).max(focused as u8 as f32);
    let alpha = idle_alpha.max(active);
    let c = muted_color().lerp(text_color(), h.max(focused as u8 as f32)).lerp(accent_color(), t).fade(alpha);
    if h > 0.01 {
        ui.painter().fill(a, Corner::Radius(0.), highlight().fade(h));
    }
    if bordered {
        ui.painter().stroke(a, Corner::Radius(0.), 1., border_inactive().lerp(border_active(), active));
    } else if focused {
        ui.painter().stroke(a, Corner::Radius(0.), 1., border_active());
    }
    ui.painter().icon(a.center(), (a.width().min(a.height()) * 0.58).round(), glyph, c);
    if r.hovered && !label.is_empty() {
        tooltip(ui.ctx, r.id, r.rect, label);
    }
    r.clicked()
}

fn flat_text_button(ui: &mut Ui, key: impl std::hash::Hash, a: Rect, label: &str, primary: bool, on: bool) -> bool {
    flat_text_button_ex(ui, key, a, label, label, primary, on)
}

fn flat_text_button_ex(
    ui: &mut Ui,
    key: impl std::hash::Hash,
    a: Rect,
    label: &str,
    access_label: &str,
    primary: bool,
    on: bool,
) -> bool {
    let (r, h) = hit(ui, key, a, access_label);
    let t = ui.ctx.animate_bool(r.id.with("on"), on, Tuning::SNAP).clamp(0., 1.);
    let focused = ui.ctx.shows_focus(r.id);
    let (fill_c, stroke_c, fg_c) = if primary {
        (
            accent_color().lerp(text_color(), 0.08 * h),
            accent_color(),
            ink_color(),
        )
    } else if on {
        (
            bg().lerp(highlight(), h),
            border_active(),
            accent_color(),
        )
    } else {
        (
            bg().lerp(highlight(), h),
            border_inactive().lerp(border_active(), h.max(t).max(focused as u8 as f32)),
            muted_color().lerp(text_color(), h.max(focused as u8 as f32)),
        )
    };
    let mut p = ui.painter();
    p.fill(a, Corner::Radius(0.), fill_c);
    p.stroke(a, Corner::Radius(0.), 1., stroke_c);
    drop(p);
    center_snug(ui, a.shrink2(vec2(6., 0.)), label, 12.5, Weight::Semibold, fg_c);
    if r.hovered && access_label != label && !access_label.is_empty() {
        tooltip(ui.ctx, r.id, r.rect, access_label);
    }
    r.clicked()
}

fn draw_outline_triangle(p: &mut rust_glass::paint::Painter<'_>, c: Vec2, r: f32, right: bool, color: Color) {
    let dir = if right { 1. } else { -1. };
    let tip = c + vec2(dir * r * 0.62, 0.);
    let top = c + vec2(-dir * r * 0.52, -r * 0.62);
    let bot = c + vec2(-dir * r * 0.52, r * 0.62);
    p.line(top, tip, 1.2, color);
    p.line(tip, bot, 1.2, color);
    p.line(bot, top, 1.2, color);
}

fn draw_shuffle_arrows(p: &mut rust_glass::paint::Painter<'_>, c: Vec2, color: Color) {
    let ty = c.y - 2.6;
    p.line(vec2(c.x - 5.2, ty), vec2(c.x + 5.0, ty), 1.15, color);
    p.line(vec2(c.x + 2.5, ty - 2.2), vec2(c.x + 5.0, ty), 1.15, color);
    p.line(vec2(c.x + 2.5, ty + 2.2), vec2(c.x + 5.0, ty), 1.15, color);
    let by = c.y + 2.6;
    p.line(vec2(c.x - 5.0, by), vec2(c.x + 5.2, by), 1.15, color);
    p.line(vec2(c.x - 2.5, by - 2.2), vec2(c.x - 5.0, by), 1.15, color);
    p.line(vec2(c.x - 2.5, by + 2.2), vec2(c.x - 5.0, by), 1.15, color);
}

fn draw_pause_bars(p: &mut rust_glass::paint::Painter<'_>, c: Vec2, h: f32, color: Color) {
    let bar_w = 2.0;
    let gap = 3.2;
    p.fill(rect(c.x - gap * 0.5 - bar_w, c.y - h * 0.5, bar_w, h), Corner::Radius(0.), color);
    p.fill(rect(c.x + gap * 0.5, c.y - h * 0.5, bar_w, h), Corner::Radius(0.), color);
}

fn displayed_progress(position_ms: u64, duration_ms: u64, seek: Option<f32>) -> f32 {
    if let Some(seek) = seek {
        return seek.clamp(0., 1.);
    }
    let ms = position_ms / 125 * 125;
    (ms as f32 / duration_ms.max(1) as f32).clamp(0., 1.)
}

fn search_focused_now(ctx: &Context, search_id: Option<Id>) -> bool {
    search_id.is_some_and(|id| ctx.key_focus() == Some(id))
}

impl Desk {
    fn remote_volume_locked_text(&self) -> bool {
        self.remote_target().is_some_and(|id| {
            self.v
                .connect
                .cluster
                .as_ref()
                .and_then(|c| c.active())
                .is_some_and(|d| d.id == id && d.disable_volume)
        })
    }

    pub(super) fn text_layout(&mut self, ctx: &mut Context) {
        let s = ctx.screen;
        let pad = self.look.gap;
        self.v.library_typing = false;
        let top = if self.v.fullscreen { pad } else { chrome::top_inset(CHROME_H) };
        chrome::set_line(CHROME_H);
        let song = self.audio.now_playing.clone();
        let mix_editor = self.mixer.editor.is_some();
        let (mix_t, mix_full) = if mix_editor { self.mix_panel_motion(ctx) } else { (0., 0.) };
        let pane_mode = !mix_editor && !matches!(self.v.pane, Pane::None | Pane::Lyrics);
        let lyrics_mode = !mix_editor && self.v.pane == Pane::Lyrics;
        if pane_mode {
            self.v.last_pane = self.v.pane;
        }
        let expand = shell::player_slide(ctx, self.v.expanded);
        let full_page = mix_editor && mix_full >= 0.999;

        let nav = rect(pad, top, (s.width() - 2. * pad).max(40.), NAV_H).snap(ctx.pixels_per_point);
        let bar = rect(pad, s.bottom() - pad - BAR_H, (s.width() - 2. * pad).max(40.), BAR_H).snap(ctx.pixels_per_point);
        let col_top = nav.bottom() + pad;
        let col_bottom = bar.top() - pad;
        let col_h = (col_bottom - col_top).max(40.);

        let side_w = self.side_width();
        let most = s.width() - 3. * pad - PAGE_MIN;
        let side_reserve = if pane_mode {
            Some(side_w + pad)
        } else {
            mix_editor.then_some(self.look.side + pad)
        };
        let (edge, room) = self.fit_library(ctx, most, side_reserve, self.v.expanded || full_page);
        let fold = ctx.animate_bool(Id::new("library-fold"), self.v.rail, SLIDE).clamp(0., 1.);
        let shelf = rect(pad, col_top, lerp(self.library_width(room), RAIL, fold), col_h).snap(ctx.pixels_per_point);

        let covers = s.width() - RAIL - side_w - 4. * pad < PAGE_MIN;
        let side = Rect {
            min: vec2(s.right() - pad - side_w, lerp(col_top, top, expand)),
            max: vec2(s.right() - pad, lerp(col_bottom, s.bottom() - pad, expand)),
        }
        .snap(ctx.pixels_per_point);

        let place = self.mix_place(s, shelf.right(), (col_top, col_bottom), mix_t, mix_full);
        let overlay_mix = mix_editor && place.docked.left() - shelf.right() - 2. * pad < 310.;
        let main_right = if full_page || overlay_mix {
            s.right()
        } else if mix_editor {
            place.docked.left()
        } else if pane_mode && !covers {
            side.left()
        } else {
            s.right()
        };
        let main_frame = Rect {
            min: vec2(shelf.right() + pad, col_top),
            max: vec2((main_right - pad).max(shelf.right() + pad + 40.), col_bottom),
        }
        .snap(ctx.pixels_per_point);

        let over = if covers && pane_mode && !mix_editor { side } else { Rect::default() };
        self.v.floating = [
            bar,
            over,
            Rect::default(),
            Rect::default(),
            if mix_editor { place.now } else { Rect::default() },
        ];
        self.dj.anchor = dj::NOWHERE;

        let search_focused = search_focused_now(ctx, self.v.search_id);
        let show_chrome = (1. - expand).clamp(0., 1.);
        if show_chrome > 0.001 {
            text_frame(ctx, "text-nav", nav, tr("Nav"), Order::Bar, 0., false, search_focused, show_chrome, |ui| {
                self.nav_bar_text(ui, nav);
            });
            if !full_page {
                text_frame(ctx, "text-library", shelf, tr("Library"), Order::Bar, 0., false, false, show_chrome, |ui| {
                    if fold > 0.5 {
                        self.library_rail_text(ui);
                    } else {
                        self.library_panel_text(ui);
                    }
                });
                self.library_drop_target(ctx, shelf, 0.);
            }
        }
        self.library_edge(ctx, shelf, edge.filter(|_| !full_page), room);

        if !full_page && show_chrome > 0.001 {
            ctx.background().fill(main_frame, Corner::Radius(0.), bg().fade(show_chrome));
            let search_body = matches!(&self.route, Route::Search(q) if !q.is_empty());
            let body = if search_body {
                Rect {
                    min: vec2(main_frame.left() + 20., main_frame.top() + 8.),
                    max: vec2((main_frame.right() - 20.).max(main_frame.left() + 40.), main_frame.bottom() - 1.),
                }
            } else {
                Rect {
                    min: vec2(main_frame.left() + 1., main_frame.top() + 8.),
                    max: main_frame.max - vec2(1., 1.),
                }
            };
            match song.as_ref().filter(|_| lyrics_mode) {
                Some(song) => self.lyrics_page_text(ctx, main_frame, song, show_chrome),
                None => self.content(ctx, body, (1. - expand * 2.).max(0.), (20., 16.), (20., 16.), (0., 0.), 1., 0.),
            }
            let main_hovered = ctx.input.pointer.is_some_and(|p| main_frame.contains(p));
            let main_active = ctx.animate_bool(Id::new("text-main-active"), main_hovered, Tuning::SNAP).clamp(0., 1.);
            let main_chrome = ctx.layer(Id::new("text-main-chrome"), Order::Bar);
            frame_border_and_title(ctx, main_chrome, Id::new("text-main"), main_frame, tr("Main"), main_active, show_chrome);
            self.v.page_targets = self.v.right_targets.len();
        } else {
            self.v.page_targets = 0;
        }

        if mix_editor && mix_t > 0.001 && expand < 0.999 {
            if mix_full < 0.001 && mix_t >= 0.999 {
                self.mix_edge(ctx, &place);
            }
            text_frame(ctx, "mix-panel", place.now, tr("Mix"), Order::Bar, 0., false, false, mix_t * show_chrome, |ui| {
                self.mix_panel(ui);
            });
        }

        if show_chrome > 0.001 {
            text_frame(ctx, "text-playing", bar, tr("Playing"), Order::Bar, 0., false, false, show_chrome, |ui| {
                self.bar_text(ui, bar);
            });
        }

        if expand > 0.001 {
            ctx.background().fill(s, Corner::Radius(0.), bg().fade(expand));
            let right = if pane_mode { side.left() - pad } else { s.right() - pad };
            let area = Rect {
                min: vec2(pad, top),
                max: vec2(right.max(pad + 120.), s.bottom() - pad),
            };
            self.stage(ctx, area, area, expand);
        }

        if pane_mode {
            let side_order = if covers { Order::Window } else { Order::Bar };
            text_frame(ctx, "text-sidebar", side, tr("Sidebar"), side_order, 0., false, false, 1., |ui| {
                self.side_panel(ui);
            });
            if !covers && expand < 0.001 {
                self.side_edge(ctx, side);
            }
        } else {
            self.v.pane_seen = None;
            self.v.side_peek = false;
        }

        self.recent_searches(ctx);
        self.library_menu(ctx);
        self.more_menu(ctx, if expand > 0.5 { f32::MAX } else { bar.width() });
        self.key_menu(ctx);
        self.tempo_menu(ctx);
        self.mix_menu(ctx);
        self.leave_mix(ctx);
    }

    fn nav_bar_text(&mut self, ui: &mut Ui, a: Rect) {
        let cy = a.center().y;
        let btn = 28.;
        let gap = 4.;
        let mut lx = a.left() + 8.;

        for (glyph, label, enabled, back) in [
            (Icon::ChevronLeft, "Back", !self.v.past.is_empty(), true),
            (Icon::ChevronRight, "Forward", !self.v.forward.is_empty(), false),
        ] {
            let b = rect(lx, cy - btn * 0.5, btn, btn);
            if enabled {
                if flat_icon_button(ui, label, b, glyph, tr(label), false, 0.72) {
                    if back { self.history_back(); } else { self.history_forward(); }
                }
            } else {
                ui.painter().icon(b.center(), 16., glyph, border_inactive().fade(0.65));
            }
            lx += btn + gap;
        }

        let home_rect = rect(lx, cy - btn * 0.5, btn, btn);
        if flat_icon_button(ui, "nav-home", home_rect, Icon::Home, tr("Home"), matches!(self.route, Route::Home(_)), 0.72) {
            self.visit(Route::home());
        }
        lx += btn + 12.;

        let mut rx = a.right() - 8.;
        let me_rect = rect(rx - btn, cy - btn * 0.5, btn, btn);
        self.me_text(ui, me_rect);
        rx -= btn + gap;

        let friends_rect = rect(rx - btn, cy - btn * 0.5, btn, btn);
        let friends_on = self.v.pane == Pane::Friends;
        if flat_icon_button(ui, "nav-friends", friends_rect, Icon::People, tr("Listening activity"), friends_on, 0.65) {
            self.flip(Pane::Friends);
        }
        rx -= btn + gap;

        for (glyph, label, route) in [
            (Icon::Gear, "Settings", Route::Settings),
            (Icon::Palette, "Themes", Route::Themes),
            (Icon::Folder, "Local files", Route::Files),
            (Icon::Clock, "Recents", Route::Recents(0)),
        ] {
            let b = rect(rx - btn, cy - btn * 0.5, btn, btn);
            let on = self.route == route || (route == Route::Themes && matches!(self.route, Route::Theme(_)));
            if flat_icon_button(ui, ("nav", label), b, glyph, tr(label), on, 0.65) {
                self.visit(route);
            }
            rx -= btn + gap;
        }

        let room = (rx - 8. - lx).max(100.);
        let search_w = room.min(420.);
        let search_rect = rect(lx, cy - 15., search_w, 30.);
        self.search_box_text(ui, search_rect);
    }

    fn search_box_text(&mut self, ui: &mut Ui, a: Rect) {
        let submit = ui.ctx.input.key(Key::Enter) && !self.dj.editing && self.v.menu.is_none();
        let hint_full = tr("What do you want to play?");
        let style = TextStyle::new(ui.ctx.theme.body_size * 0.88);
        let short = fitted(ui, hint_full, &style, (a.width() - 48.).max(24.));
        let hint = short.as_ref().map_or(hint_full, |t| t.as_str());

        let prev_h = std::mem::replace(&mut ui.ctx.theme.control_height, a.height());
        let prev_ring = std::mem::replace(&mut ui.ctx.theme.focus_ring, false);
        let r = ui.in_rect("text-search", a, |ui| {
            ui.add(TextEdit::new(&mut self.v.query).search().plain().hint(hint).width(a.width()))
        });
        ui.ctx.theme.focus_ring = prev_ring;
        ui.ctx.theme.control_height = prev_h;
        ui.ctx.access_label(r.id, tr("Search"));

        let hover_t = ui.ctx.animate_bool(r.id.with("box-hover"), r.hovered, Tuning::SNAP).clamp(0., 1.);
        let focus_t = ui.ctx.animate_bool(r.id.with("box-focus"), r.focused, Tuning::SNAP).clamp(0., 1.);
        let stroke_t = hover_t.max(focus_t);
        if stroke_t > 0.01 {
            let stroke_col = border_inactive().lerp(border_active(), focus_t).fade(stroke_t);
            ui.painter().stroke(a, Corner::Radius(0.), 1., stroke_col);
        }
        if focus_t > 0.01 {
            let legend = tr("Search");
            let lst = TextStyle::new(10.5).weight(Weight::Medium);
            let l = ui.layout_text(legend, &lst);
            let lx = a.left() + 8.;
            let mask = rect(lx - 3., a.top() - 2., l.size.x + 6., 4.);
            let mut p = ui.painter();
            p.fill(mask, Corner::Radius(0.), bg());
            p.text(vec2(lx.round(), (a.top() - l.size.y * 0.5).round()), &l, border_active().fade(focus_t));
        }

        (self.v.search_rect, self.v.search_id) = (r.rect, Some(r.id));
        if std::mem::take(&mut self.v.focus_search) {
            ui.ctx.set_focus(Some(r.id));
            ui.ctx.request_repaint();
        }
        let had = std::mem::replace(&mut self.v.searching, r.focused);
        self.v.editing |= r.focused;
        if r.focused && !had {
            self.dj_close();
        }
        if r.focused && !had && self.v.query.trim().is_empty() {
            self.v.search_history_open = true;
            self.refresh_history(ui.ctx.time, false);
        }
        if r.changed {
            self.v.search_history_open = false;
            self.v.suggest_open = false;
            self.v.search_at = Some(ui.ctx.time + 0.31);
        }
        let submit = submit && (r.focused || (had && ui.ctx.key_focus().is_none()));
        if !submit && self.v.search_at.is_none_or(|at| ui.ctx.time < at) {
            return;
        }
        self.v.search_at = None;
        self.v.search_history_open = false;
        self.v.suggest_open = false;
        self.v.suggest_at = None;
        let q = self.v.query.trim().to_owned();
        if let Some(route) = Route::link(&q) {
            ui.ctx.set_focus(None);
            self.go(route);
        } else if matches!(self.route, Route::Search(_)) {
            self.route = Route::Search(q.clone());
            self.v.transition = Transition::Reveal;
            self.v.transition_at = -1.;
            self.v.entered = -1.;
            let r = self.route.clone();
            self.ensure(&r);
        } else if !q.is_empty() {
            self.go(Route::Search(q.clone()));
        }
        if submit {
            self.extra.remember(&q);
            ui.ctx.set_focus(None);
        }
    }

    fn me_text(&mut self, ui: &mut Ui, a: Rect) {
        let (r, h) = hit(ui, "me", a, tr("Profile and settings"));
        let art = match self.pages.get(&Route::Profile).map(AsRef::as_ref) {
            Some(Page::Profile(p)) => p.avatar.clone(),
            _ => ImageSet::default(),
        };
        self.cover(ui, a.shrink(1.), &art, false, Icon::User);
        let on = self.route == Route::Settings;
        let focused = ui.ctx.shows_focus(r.id);
        let stroke = if on || focused {
            border_active()
        } else {
            border_inactive().lerp(border_active(), h)
        };
        ui.painter().stroke(a, Corner::Radius(0.), 1., stroke);
        if r.hovered {
            tooltip(ui.ctx, r.id, a, tr("Profile and settings"));
        }
        if r.clicked() {
            if self.route != Route::Settings {
                self.v.next_transition = Some(Transition::SlideX(1.0));
            }
            self.go(Route::Settings);
        }
    }

    fn library_panel_text(&mut self, ui: &mut Ui) {
        let a = ui.available();
        let shift = self.download_header(ui, a);
        let pad_x = 12.;
        let w = (a.width() - pad_x * 2.).max(60.);
        let top_y = 12. + shift;
        let head = sub(a, pad_x, top_y, w, 28.);

        let btn = 26.;
        let gap = 4.;
        let mut rx = head.right();
        let whole_visible = w >= 196.;
        if whole_visible {
            let whole = self.route == Route::library();
            let label = if whole { tr("Back") } else { tr("Expand Your Library") };
            let c = rect(rx - btn, head.center().y - btn * 0.5, btn, btn);
            if flat_icon_button(ui, "whole-library", c, Icon::Widen, label, whole, 0.6) {
                if whole { self.history_back(); } else { self.visit(Route::library()); }
            }
            rx -= btn + gap;
        }

        let create_label = tr("Create");
        let create_w = ui.ctx.measure(create_label, 12.5, Weight::Semibold).x + 28.;
        let words = rx - head.left() >= create_w + 104.;
        let cw = if words { create_w } else { btn };
        let cr = rect(rx - cw, head.center().y - btn * 0.5, cw, btn);
        let create_open = matches!(self.v.menu, Some(Menu::Create)) && !self.menu_leaves();
        let create_clicked = if words {
            let (r, h) = hit(ui, "create", cr, create_label);
            let focused = ui.ctx.shows_focus(r.id);
            let active = h.max(create_open as u8 as f32).max(focused as u8 as f32);
            if active > 0.01 {
                ui.painter().fill(cr, Corner::Radius(0.), highlight().fade(active));
            }
            let col = if create_open { accent_color() } else { muted_color().lerp(text_color(), active) };
            ui.painter().icon(vec2(cr.left() + 12., cr.center().y), 13., Icon::Plus, col);
            text(ui, sub(cr, 22., 0., (cr.width() - 24.).max(4.), cr.height()), create_label, 12.5, Weight::Semibold, col);
            r.clicked()
        } else {
            flat_icon_button(ui, "create", cr, Icon::Plus, tr("Create playlist or folder"), create_open, 0.7)
        };
        if create_clicked {
            self.popup(ui.ctx, Menu::Create);
        }
        rx -= cw + gap;

        let title = tr("Your Library");
        let fold_w = (rx - head.left()).max(28.);
        let fold_rect = rect(head.left(), head.top(), fold_w, head.height());
        let (fr, fh) = hit(ui, "fold", fold_rect, tr("Collapse Your Library"));
        if fh > 0.01 {
            ui.painter().fill(fold_rect, Corner::Radius(0.), highlight().fade(fh));
        }
        ui.painter().icon(vec2(fold_rect.left() + 10., fold_rect.center().y), 14., Icon::PanelClose, muted_color().lerp(text_color(), fh));
        text(ui, sub(fold_rect, 24., 0., (fold_rect.width() - 26.).max(4.), fold_rect.height()), title, 13.5, Weight::Bold, text_color());
        if fr.hovered {
            tooltip(ui.ctx, fr.id, fold_rect, tr("Collapse Your Library"));
        }
        if fr.clicked() {
            self.fold_library(true);
        }

        let kinds_y = top_y + 36.;
        let kinds_h = self.kinds(ui, sub(a, pad_x, kinds_y, w, 28.));
        let ctrl_y = kinds_y + kinds_h + 8.;
        let ctrl = sub(a, pad_x, ctrl_y, w, 28.);

        let on = self.v.library_search;
        let t = ui.ctx.animate_bool(ui.make_id("search-open"), on, Tuning::new(0.32, 1.)).clamp(0., 1.);
        let ease = |x: f32| {
            let x = x.clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        let field_w = lerp(0., (w - 64.).max(40.), ease(t));
        if field_w > 4. {
            let field = rect(ctrl.left() + 30., ctrl.top(), field_w, ctrl.height());
            self.library_field(ui, field, (w - 64.).max(40.), t);
        }
        if library::search_cross(ui, rect(ctrl.left(), ctrl.top(), 26., 28.), t, on) {
            self.search_library(ui.ctx, !on);
        }

        let sort_label = tr(LibrarySort::ALL[self.extra.library_sort as usize].1);
        let max_word = (w - 68.).max(24.);
        let word_w = ui.ctx.measure(sort_label, 12.5, Weight::Regular).x.min(max_word);
        let sort_w = 26. + if on { 0. } else { word_w + 6. };
        let sr = rect(ctrl.right() - sort_w, ctrl.top(), sort_w, ctrl.height());
        let (shr, sh) = hit(ui, "sort", sr, tr("Sort and view"));
        let open = ui.ctx.popup_open(Self::sort_id());
        let sk = sh.max(open as u8 as f32);
        if sk > 0.01 {
            ui.painter().fill(sr, Corner::Radius(0.), highlight().fade(sk));
        }
        let scol = muted_color().lerp(text_color(), sk);
        if !on {
            text(ui, sub(sr, 4., 0., word_w + 2., sr.height()), sort_label, 12.5, Weight::Regular, scol);
        }
        ui.painter().icon(vec2(sr.right() - 12., sr.center().y), 14., self.extra.library_view.icon(), scol);
        self.v.library_sort = sr;
        if shr.clicked() {
            ui.ctx.toggle_popup(Self::sort_id());
        }

        let list_top = a.top() + ctrl_y + 34.;
        self.items(ui, Rect { min: vec2(a.left(), list_top), max: a.max }, false);
    }

    fn library_rail_text(&mut self, ui: &mut Ui) {
        let a = ui.available();
        let b = rect(a.center().x - 18., a.top() + 12., 36., 32.);
        if flat_icon_button(ui, "unfold", b, Icon::PanelOpen, tr("Open library"), false, 0.72) {
            self.fold_library(false);
        }
        let c = rect(a.center().x - 18., a.top() + 50., 36., 32.);
        let open = matches!(self.v.menu, Some(Menu::Create)) && !self.menu_leaves();
        if flat_icon_button(ui, "create", c, Icon::Plus, tr("Create playlist or folder"), open, 0.72) {
            self.popup(ui.ctx, Menu::Create);
        }
        let shift = self.rail_download(ui, Rect { min: a.min + vec2(0., 88.), max: a.max });
        self.items(ui, Rect { min: vec2(a.left(), a.top() + 88. + shift), max: a.max }, true);
    }

    fn bar_text(&mut self, ui: &mut Ui, a: Rect) {
        let inner = a.shrink2(vec2(10., 8.));
        let w = inner.width();
        let top_h = 52.;
        let top_row = rect(inner.left(), inner.top() + 2., w, top_h);
        let song = self.audio.now_playing.clone();
        let speaking = song.as_ref().is_some_and(|t| t.narration.is_some());
        if speaking {
            self.v.seek = None;
        }

        let transport_w = 172.;
        let center_x = top_row.center().x;
        let transport_rect = rect(center_x - transport_w * 0.5, top_row.top(), transport_w, top_h);
        self.transport_text(ui, transport_rect, song.as_ref());

        let left_w = (transport_rect.left() - top_row.left() - 8.).max(60.);
        self.track_info_text(ui, rect(top_row.left(), top_row.top(), left_w, top_h), song.as_ref());

        let right_x = transport_rect.right() + 8.;
        let right_w = (top_row.right() - right_x).max(60.);
        self.right_tools_text(ui, rect(right_x, top_row.top(), right_w, top_h));

        let seek_rect = rect(inner.left(), a.bottom() - 24., w, 16.);
        if !speaking {
            self.progress_text(ui, seek_rect);
        }
    }

    fn track_info_text(&mut self, ui: &mut Ui, a: Rect, song: Option<&Track>) {
        let Some(t) = song else {
            let line_h = 18.5;
            let y = a.center().y - line_h;
            text(ui, rect(a.left(), y, a.width(), line_h), tr("Nothing playing"), 14., Weight::Bold, text_color());
            text(ui, rect(a.left(), y + line_h, a.width(), line_h), tr("Press play for Liked Songs"), 13., Weight::Regular, muted_color());
            return;
        };

        let show_cover = self.extra.theme_switch("player-cover");
        let mut x = a.left();
        if show_cover && a.width() >= 120. {
            let cov = rect(x, a.center().y - 16., 32., 32.);
            if t.narration.is_some() {
                dj::artwork(ui, cov, &self.audio);
            } else {
                self.cover(ui, cov, &t.art, false, Icon::Music);
            }
            ui.painter().stroke(cov, Corner::Radius(0.), 1., border_inactive().fade(0.6));
            let r = hit(ui, "text-cover-expand", cov, tr("Expand player")).0;
            if r.clicked() {
                self.expand_player();
            } else if r.secondary_clicked {
                self.song_menu(ui.ctx);
            }
            x += 40.;
        }

        let can_like = !local_files::is_local_uri(&t.uri) && t.narration.is_none();
        let like_w = if can_like { 26. } else { 0. };
        let max_text_w = (a.right() - x - like_w - if can_like { 12. } else { 0. }).max(24.);
        let title_str = if t.title.is_empty() { tr("Untitled") } else { item_title(&t.uri, &t.title) };
        let title_w = ui.ctx.measure(title_str, 14., Weight::Bold).x;
        let artist_w = ui.ctx.measure(&t.artist_names, 13., Weight::Regular).x + if t.explicit { 17. } else { 0. };
        let text_w = title_w.max(artist_w).min(max_text_w).max(24.);
        let line_h = 19.;
        let top_y = a.center().y - 18.5;
        let title_rect = rect(x, top_y, text_w, line_h);
        self.v.right_targets.push((rect(x, a.top(), text_w, a.height()), Menu::track(t.clone(), None)));
        let (tr_res, th) = hit(ui, "text-now-title", title_rect, title_str);
        text(ui, title_rect, title_str, 14., Weight::Bold, text_color().lerp(accent_color(), th));
        if tr_res.clicked() {
            self.expand_player();
        }

        let mut by_x = x;
        let mut by_w = text_w;
        if t.explicit {
            let used = explicit_badge(ui, rect(by_x, top_y + line_h, 17., 18.));
            by_x += used;
            by_w = (by_w - used).max(8.);
        }
        let by_rect = rect(by_x, top_y + line_h, by_w, 18.);
        let artist_menu = self.artist_line(ui, ui.make_id("text-now-by"), by_rect, t, 13.);
        if tr_res.secondary_clicked && !artist_menu {
            self.popup(ui.ctx, Menu::track(t.clone(), None));
        }

        if can_like {
            let lx = (x + text_w + 12.).min(a.right() - 24.);
            let like_rect = rect(lx, a.center().y - 12., 24., 24.);
            let saved = self.saved(&t.uri);
            let label = if saved { tr("Remove from Liked Songs") } else { tr("Add to Liked Songs") };
            let (lr, lh) = hit(ui, "text-like", like_rect, label);
            let lf = ui.ctx.shows_focus(lr.id);
            let lt = ui.ctx.animate_bool(lr.id.with("on"), saved, Tuning::SNAP).clamp(0., 1.);
            if lh > 0.01 {
                ui.painter().fill(like_rect, Corner::Radius(0.), highlight().fade(lh));
            }
            if lf {
                ui.painter().stroke(like_rect, Corner::Radius(0.), 1., border_active());
            }
            let lc = text_color().lerp(accent_color(), lt).fade(0.80f32.max(lh).max(lt).max(lf as u8 as f32));
            ui.painter().icon(like_rect.center(), 16., if saved { Icon::CheckCircle } else { Icon::PlusCircle }, lc);
            if lr.hovered && !label.is_empty() {
                tooltip(ui.ctx, lr.id, lr.rect, label);
            }
            if lr.clicked() {
                self.like(ui.ctx, t);
            }
        }
    }

    fn transport_text(&mut self, ui: &mut Ui, a: Rect, song: Option<&Track>) {
        let cy = a.center().y;
        let cx = a.center().x;
        let audio = self.audio.clone();
        let dj = audio.context_uri == rustify_core::dj::URI;
        let episode = song.is_some_and(|t| t.uri.starts_with("spotify:episode:"));
        let speaks = song.is_some_and(|t| t.narration.is_some());
        let (shuffle_icon, shuffle_label) = self.shuffle_look(true);
        let (repeat_icon, repeat_label) = match audio.repeat {
            _ if dj => (Icon::Music, tr("Skip speech")),
            RepeatMode::Off => (Icon::Refresh, tr("Repeat is off")),
            RepeatMode::Context => (Icon::Refresh, tr("Repeating all")),
            RepeatMode::Track => (Icon::RepeatOne, tr("Repeating this song")),
        };

        let group_hover = ui.ctx.animate_bool(
            ui.make_id("text-transport-hover"),
            ui.ctx.input.pointer.is_some_and(|p| a.contains(p)),
            Tuning::SNAP,
        ).clamp(0., 1.);
        let idle_alpha = 0.28 + 0.72 * group_hover;

        let btn = 24.;
        let draw_glyph_btn = |ui: &mut Ui, key: &str, x: f32, label: &str, active: bool, draw: &dyn Fn(&mut rust_glass::paint::Painter<'_>, Vec2, Color)| -> bool {
            let b = rect(x - btn * 0.5, cy - btn * 0.5, btn, btn);
            let (r, h) = hit(ui, key, b, label);
            let focused = ui.ctx.shows_focus(r.id);
            let t = ui.ctx.animate_bool(r.id.with("on"), active, Tuning::SNAP).clamp(0., 1.);
            let alpha = idle_alpha.max(h).max(t).max(focused as u8 as f32);
            let color = muted_color().lerp(text_color(), h.max(focused as u8 as f32)).lerp(accent_color(), t).fade(alpha);
            if h > 0.01 {
                ui.painter().fill(b, Corner::Radius(0.), highlight().fade(h));
            }
            if focused {
                ui.painter().stroke(b, Corner::Radius(0.), 1., border_active());
            }
            let mut p = ui.painter();
            draw(&mut p, b.center(), color);
            drop(p);
            if r.hovered && !label.is_empty() {
                tooltip(ui.ctx, r.id, r.rect, label);
            }
            r.clicked()
        };

        if !dj {
            if shuffle_icon == Icon::SmartShuffle {
                let sb = rect(cx - 64. - 12., cy - 12., 24., 24.);
                if flat_icon_button(ui, "text-shuffle", sb, shuffle_icon, shuffle_label, audio.shuffle, idle_alpha) {
                    self.toggle_shuffle_active();
                }
            } else if draw_glyph_btn(ui, "text-shuffle", cx - 64., shuffle_label, audio.shuffle, &draw_shuffle_arrows) {
                self.toggle_shuffle_active();
            }
        }

        if episode {
            let b = rect(cx - 32. - 16., cy - 12., 32., 24.);
            if flat_text_button_ex(ui, "text-back-15", b, "-15s", tr("Back 15 seconds"), false, false) {
                self.seek_by(ui.ctx, -15_000);
            }
        } else if draw_glyph_btn(ui, "text-prev", cx - 32., tr("Previous"), false, &|p, mid, c| {
            draw_outline_triangle(p, mid, 7.6, false, c);
        }) {
            self.skip(-1);
        }

        let playing = audio.is_playing();
        let play_rect = rect(cx - 14., cy - 14., 28., 28.);
        let (pr, ph) = hit(ui, "text-play", play_rect, if playing { tr("Pause") } else { tr("Play") });
        let pf = ui.ctx.shows_focus(pr.id);
        let p_alpha = idle_alpha.max(ph).max(pf as u8 as f32);
        let p_col = muted_color().lerp(text_color(), ph.max(pf as u8 as f32)).fade(p_alpha);
        if ph > 0.01 {
            ui.painter().fill(play_rect, Corner::Radius(0.), highlight().fade(ph));
        }
        if pf {
            ui.painter().stroke(play_rect, Corner::Radius(0.), 1., border_active());
        }
        if audio.audio_loading || self.v.pending_play.is_some() {
            ui.in_rect("text-play-wait", play_rect.shrink(6.), |ui| {
                ui.add(Spinner::new().size(16.).color(text_color()));
            });
        } else if playing {
            let mut p = ui.painter();
            draw_pause_bars(&mut p, play_rect.center(), 11., p_col);
        } else {
            ui.painter().icon(play_rect.center(), 12.5, Icon::Play, p_col);
        }
        if pr.clicked() {
            self.toggle();
        }

        if episode {
            let b = rect(cx + 32. - 16., cy - 12., 32., 24.);
            if flat_text_button_ex(ui, "text-fwd-15", b, "+15s", tr("Forward 15 seconds"), false, false) {
                self.seek_by(ui.ctx, 15_000);
            }
        } else if draw_glyph_btn(ui, "text-next", cx + 32., tr("Next"), false, &|p, mid, c| {
            draw_outline_triangle(p, mid, 7.6, true, c);
        }) {
            self.skip(1);
        }

        if !dj || speaks {
            let rb = rect(cx + 64. - 12., cy - 12., 24., 24.);
            let r_on = !dj && audio.repeat != RepeatMode::Off;
            if flat_icon_button(ui, "text-repeat", rb, repeat_icon, repeat_label, r_on, idle_alpha) {
                if dj {
                    self.dj_skip_speech(ui.ctx);
                } else {
                    self.cycle_repeat_active();
                }
            }
        }

        if !dj && a.width() >= 200. {
            let mb = rect(cx + 94. - 12., cy - 12., 24., 24.);
            self.v.mix_button = mb;
            if flat_icon_button(ui, "text-mix", mb, Icon::Crossfade, tr("Mix all songs"), self.extra.global_mix.on, idle_alpha) {
                ui.ctx.toggle_popup(Self::mix_menu_id());
            }
        } else {
            self.v.mix_button = Rect::default();
        }
    }

    fn right_tools_text(&mut self, ui: &mut Ui, a: Rect) {
        let cy = a.center().y;
        let btn = 24.;
        let gap = 4.;
        let mut rx = a.right();

        let group_hover = ui.ctx.animate_bool(
            ui.make_id("text-right-hover"),
            ui.ctx.input.pointer.is_some_and(|p| a.contains(p)),
            Tuning::SNAP,
        ).clamp(0., 1.);
        let idle_alpha = 0.28 + 0.72 * group_hover;

        let expand_rect = rect(rx - btn, cy - btn * 0.5, btn, btn);
        if flat_icon_button(ui, "text-expand", expand_rect, Icon::ArrowsOut, tr("Expand player"), self.v.expanded, idle_alpha) {
            self.expand_player();
        }
        rx -= btn + gap;

        let more_rect = rect(rx - btn, cy - btn * 0.5, btn, btn);
        rx -= btn + gap;

        let show_dj = self.dj_access == Some(true) && a.width() >= 254.;
        let fixed_w = btn * 6. + gap * 5. + if show_dj { btn + gap } else { 0. };
        let show_vol = a.width() >= fixed_w + 76.;
        let vol_w = if show_vol { (a.width() - fixed_w).clamp(76., 108.) } else { 0. };

        self.v.more = more_rect;
        self.v.more_has_volume = show_vol;
        let more_open = ui.ctx.popup_open(Self::more_id());
        if flat_icon_button(ui, "text-more", more_rect, Icon::Ellipsis, tr("More controls"), more_open, idle_alpha) {
            ui.ctx.toggle_popup(Self::more_id());
        }

        if show_vol {
            let vr = rect(rx - vol_w, cy - 12., vol_w, 24.);
            self.volume_text_ex(ui, vr, group_hover);
            rx -= vol_w + gap;
        }

        let show_details = rx - a.left() >= btn * 4. + gap * 3.;
        let show_devices = rx - a.left() >= btn * 3. + gap * 2.;
        let mut items = Vec::with_capacity(4);
        if show_details {
            items.push((Icon::TrackDetails, "Song details", Pane::Details));
        }
        if show_devices {
            items.push((Icon::Connect, "Devices", Pane::Connect));
        }
        items.push((Icon::MusicQueue, "Queue", Pane::Queue));
        items.push((Icon::Lyrics, "Lyrics", Pane::Lyrics));

        for (glyph, label, pane) in items {
            if rx - btn < a.left() {
                break;
            }
            let b = rect(rx - btn, cy - btn * 0.5, btn, btn);
            if flat_icon_button(ui, ("text-tool", label), b, glyph, tr(label), self.v.pane == pane, idle_alpha) {
                self.flip(pane);
            }
            rx -= btn + gap;
        }

        if show_dj && rx - btn >= a.left() {
            let b = rect(rx - btn, cy - btn * 0.5, btn, btn);
            self.dj_button(ui, b);
        }
    }

    pub(super) fn progress_text(&mut self, ui: &mut Ui, a: Rect) {
        let duration = self.audio.duration_ms.max(1);
        let pos = displayed_progress(self.audio.position_ms, duration, self.v.seek);
        let bar = rect(a.left(), (a.center().y - 8.).round(), a.width().max(40.), 16.);
        let id = ui.make_id("text-seek");
        let r = ui.interact(id, bar.expand2(vec2(0., 4.)), Sense::Drag);
        ui.focusable(id);
        if r.hovered || r.held {
            ui.ctx.cursor = Cursor::Pointer;
        }
        let mut next = pos;
        let mut commit = false;
        if let Some(num) = ui.ctx.take_access_number(id) {
            next = (num as f32).clamp(0., 1.);
            commit = true;
        } else if r.held {
            if let Some(p) = r.pointer {
                next = ((p.x - bar.left()) / bar.width().max(1.)).clamp(0., 1.);
                self.v.seek = Some(next);
            }
        } else if r.released && self.v.seek.is_some() {
            next = self.v.seek.take().unwrap_or(pos);
            commit = true;
        } else if r.focused {
            if ui.ctx.input.take_key(Key::Right) {
                next = (pos + 0.02).clamp(0., 1.);
                commit = true;
            } else if ui.ctx.input.take_key(Key::Left) {
                next = (pos - 0.02).clamp(0., 1.);
                commit = true;
            }
        }
        if commit {
            self.v.seek = None;
            self.seek_active((duration as f32 * next) as u64);
        }
        if let Some(n) = ui.access(id, Role::Slider, bar) {
            n.label(tr("Seek")).numeric(next.into(), 0., 1., Some(0.01));
        }

        let fill_w = (bar.width() * next).clamp(0., bar.width());
        let hover_t = ui.ctx.animate_bool(id.with("hover"), r.hovered || r.held || ui.ctx.shows_focus(id), Tuning::SNAP).clamp(0., 1.);
        let mut p = ui.painter();
        if hover_t > 0.01 {
            p.fill(bar, Corner::Radius(0.), highlight().fade(0.4 * hover_t));
        }
        if fill_w > 0.5 {
            p.fill(rect(bar.left(), bar.top(), fill_w, bar.height()), Corner::Radius(0.), accent_color());
        }
        if hover_t > 0.01 {
            let hx = (bar.left() + fill_w - 1.).clamp(bar.left(), (bar.right() - 2.).max(bar.left()));
            p.fill(rect(hx, bar.top(), 2., bar.height()), Corner::Radius(0.), text_color().fade(hover_t));
        }
        drop(p);

        let cur_ms = (duration as f32 * next) as u64;
        let label = format!("{} / {}", format_ms(cur_ms), format_ms(duration));
        let style = TextStyle::new(14.).weight(Weight::Semibold);
        let laid = ui.layout_text(&label, &style);
        let tx = (bar.center().x - laid.size.x * 0.5).round();
        let ty = (bar.center().y - laid.size.y * 0.5).round();
        let clip_top = bar.top().min(ty - 1.);
        let clip_h = (bar.bottom().max(ty + laid.size.y + 1.) - clip_top).max(bar.height());
        let old_clip = ui.clip;
        ui.clip = old_clip.intersect(rect(bar.left(), clip_top, fill_w, clip_h));
        ui.painter().text(vec2(tx, ty), &laid, ink_color());
        ui.clip = old_clip.intersect(rect(bar.left() + fill_w, clip_top, (bar.width() - fill_w).max(0.), clip_h));
        ui.painter().text(vec2(tx, ty), &laid, text_color());
        ui.clip = old_clip;
    }

    pub(super) fn volume_text(&mut self, ui: &mut Ui, a: Rect) {
        self.volume_text_ex(ui, a, 1.);
    }

    fn volume_text_ex(&mut self, ui: &mut Ui, a: Rect, group_hover: f32) {
        let remote = self.remote_target().map(str::to_owned);
        let locked = self.remote_volume_locked_text();
        let mut v = remote
            .as_deref()
            .and_then(|id| {
                self.v
                    .connect_volume
                    .as_ref()
                    .filter(|rv| rv.target == id)
                    .map(|rv| rv.value)
            })
            .unwrap_or(self.audio.volume)
            .clamp(0., 1.);
        let (speaker, label) = if v == 0.0 {
            (Icon::VolumeX, tr("Unmute  ·  M"))
        } else if v < 0.5 {
            (Icon::VolumeLow, tr("Mute  ·  M"))
        } else {
            (Icon::Volume, tr("Mute  ·  M"))
        };
        let cy = a.center().y;
        let idle_alpha = 0.28 + 0.72 * group_hover;
        let mute_rect = rect(a.left(), cy - 12., 24., 24.);
        let muted_clicked = ui.add_enabled(!locked, |ui| {
            flat_icon_button(ui, "text-mute", mute_rect, speaker, label, false, idle_alpha)
        });
        if muted_clicked {
            self.mute();
        }
        if a.width() <= 52. {
            return;
        }
        let track = rect(a.left() + 28., cy - 10., (a.width() - 32.).max(20.), 20.);
        let id = ui.make_id("text-volume");
        let r = ui.interact(id, track, Sense::Drag);
        ui.focusable(id);
        if !locked && (r.hovered || r.held) {
            ui.ctx.cursor = Cursor::Pointer;
        }
        let mut changed = false;
        if !locked {
            if let Some(num) = ui.ctx.take_access_number(id) {
                v = (num as f32).clamp(0., 1.);
                changed = true;
            } else if r.held || r.clicked {
                if let Some(p) = r.pointer {
                    let next = ((p.x - track.left()) / track.width().max(1.)).clamp(0., 1.);
                    if (next - v).abs() > 0.001 {
                        v = next;
                        changed = true;
                    }
                }
            } else if r.focused {
                if ui.ctx.input.take_key(Key::Right) {
                    v = (v + 0.05).clamp(0., 1.);
                    changed = true;
                } else if ui.ctx.input.take_key(Key::Left) {
                    v = (v - 0.05).clamp(0., 1.);
                    changed = true;
                }
            }
            let wheel = ui.scroll_wheel(id.with("wheel"), track, false, true);
            if wheel.y != 0.0 {
                let next = (v + wheel.y / 56.0 * 0.05).clamp(0., 1.);
                if (next - v).abs() > 0.001 {
                    v = next;
                    changed = true;
                }
            }
        }
        if let Some(n) = ui.access(id, Role::Slider, track) {
            n.label(tr("Volume")).numeric(v.into(), 0., 1., Some(0.05));
        }
        let active_t = ui.ctx.animate_bool(id.with("hover"), r.hovered || r.held || ui.ctx.shows_focus(id), Tuning::SNAP).clamp(0., 1.);
        let vis = group_hover.max(active_t);
        let fill_x = track.left() + track.width() * v;
        let dash = 4.;
        let gap = 2.5;
        let mut x = track.left();
        let unfilled = muted_color().fade(0.14 + 0.26 * vis);
        let filled = accent_color().fade(0.30 + 0.70 * vis);
        let line_y = (cy - 1.).round();
        let mut p = ui.painter();
        while x < track.right() {
            let end = (x + dash).min(track.right());
            let seg_w = (end - x).max(0.);
            if seg_w >= 1. {
                let col = if x + seg_w * 0.5 <= fill_x { filled } else { unfilled };
                p.fill(rect(x, line_y, seg_w, 2.), Corner::Radius(0.), col);
            }
            x += dash + gap;
        }
        if active_t > 0.01 {
            let tx = (fill_x - 1.).clamp(track.left(), (track.right() - 2.).max(track.left()));
            p.fill(rect(tx, cy - 8., 2., 16.), Corner::Radius(0.), text_color().fade(active_t));
        }
        if changed {
            self.change_volume(remote, v, ui.ctx.time);
        }
    }

    pub(super) fn lyrics_page_text(&mut self, ctx: &mut Context, main: Rect, song: &Track, shown: f32) {
        let body = main.shrink(1.);
        region(ctx, "text-lyrics-page", body, |ui| {
            ui.opacity = shown;
            let pad = if body.width() < 700. { 20. } else { 48. };
            self.verse(ui, body.shrink2(vec2(pad, 16.)), song, self.audio.position_ms, true);
            let close = rect(body.right() - 38., body.top() + 10., 28., 28.);
            if flat_icon_button(ui, "text-close-lyrics", close, Icon::Close, tr("Close panel"), false, 0.72) {
                self.v.pane = Pane::None;
            }
        });
    }

    pub(super) fn home_text(&mut self, ui: &mut Ui, route: &Route, id: &str, p: Option<&Page>) {
        let h = match p {
            Some(Page::Home(h)) => Some(h),
            _ => None,
        };
        if let Some(h) = h.filter(|h| !h.chips.is_empty()) {
            self.v.chips = h.chips.clone();
        }
        ui.spacing = 0.;
        let mut chips: Vec<_> = self.v.chips.iter().map(|c| (c.id.clone(), tr(&c.label).to_string())).collect();
        if !chips.iter().any(|c| c.0.is_empty()) {
            chips.insert(0, (String::new(), tr("All").into()));
        }
        let widths: Vec<f32> = chips
            .iter()
            .map(|(_, label)| ui.ctx.measure(label, 12.5, Weight::Semibold).x + 24.)
            .collect();
        let placed = flow(&widths, 8., ui.available_width().max(80.));
        let chip_rows = 1 + placed.last().map_or(0, |p| p.1);
        let chip_area = row(ui, chip_rows as f32 * 36. - 8.);
        let active = chips.iter().position(|c| c.0 == id).unwrap_or(0);
        let mut picked = None;
        for (i, (_, label)) in chips.iter().enumerate() {
            let b = sub(chip_area, placed[i].0, placed[i].1 as f32 * 36., widths[i], 28.);
            if chip_on(ui, ("home-chip", i), b, label, 12.5, i == active, None) && i != active {
                picked = Some(i);
            }
        }
        ui.space(16.);

        if self.extra.theme_switch("ascii-banner") {
            let w = ui.available_width();
            let natural = ui.ctx.measure(RUSTIFY_BANNER[1], 11., Weight::Medium).x.max(1.);
            let size = (11. * (w / natural).min(1.)).max(6.5);
            let line_h = (size * 1.15).round();
            let banner_h = line_h * RUSTIFY_BANNER.len() as f32;
            let ba = row(ui, banner_h);
            let style = TextStyle::new(size).weight(Weight::Medium);
            let acc = accent_color();
            for (n, line) in RUSTIFY_BANNER.iter().enumerate() {
                let laid = ui.layout_text(line, &style);
                ui.painter().text(vec2(ba.left(), ba.top() + n as f32 * line_h), &laid, acc);
            }
            ui.space(16.);
        }

        let Some(h) = h else {
            return self.pending(ui, route);
        };
        if h.sections.is_empty() {
            state(ui, Icon::Music, tr("Nothing in this category yet"), tr("Choose another one above"), None);
            return;
        }
        if let Some(first) = h.sections.first() {
            let w = ui.available_width();
            let cols = if w >= 720. { 4 } else if w >= 360. { 2 } else { 1 };
            let count = first.cards.len().min(8);
            for (i, b) in cells(ui, count, cols, vec2(8., 8.), 48.) {
                let c = &first.cards[i];
                let on = self.audio.is_context_active(&c.uri);
                self.shortcut_text(ui, i, b, c, on);
            }
            if first.cards.len() > 8 {
                let rest = &first.cards[8..];
                self.home_strip(ui, &first.title, rest, Route::whole(first).map(|r| (r, first.total)));
            }
        }
        for s in &h.sections[1..] {
            self.home_strip(ui, &s.title, &s.cards, Route::whole(s).map(|r| (r, s.total)));
        }

        if let Some(n) = picked {
            self.v.next_transition = Some(Transition::None);
            self.go(Route::Home(chips[n].0.clone()));
        }
    }

    fn shortcut_text(&mut self, ui: &mut Ui, n: usize, b: Rect, c: &Card, on: bool) {
        let art = sub(b, 0., 0., b.height(), b.height());
        let menu = self.card_target(c);
        self.card(ui, ("text-shortcut", n, &c.uri), b, c, menu, (art, false), |d, ui, r, h| {
            let focused = ui.ctx.shows_focus(r.id);
            let fill_c = bg().lerp(highlight(), h.max(focused as u8 as f32));
            let mut p = ui.painter();
            p.fill(b, Corner::Radius(0.), fill_c);
            if on || focused {
                p.stroke(b, Corner::Radius(0.), 1., border_active());
            }
            drop(p);
            let icon = if pages::is_liked(&c.uri) { Icon::Heart } else { Icon::Music };
            d.cover(ui, art.shrink(1.), &c.art, false, icon);
            let right_pad = if on || h > 0.01 { 36. } else { 10. };
            let tx = art.right() + 10.;
            let tw = (b.right() - right_pad - tx).max(16.);
            let title_c = if on { accent_color() } else { text_color() };
            text(ui, rect(tx, b.top(), tw, b.height()), item_title(&c.uri, &c.title), 12.5, Weight::Bold, title_c);
            let play_rect = rect(b.right() - 32., b.center().y - 12., 24., 24.);
            if on && h < 0.99 {
                let old = ui.opacity;
                ui.opacity *= 1. - h;
                bars(ui, play_rect.center(), 13., d.audio.is_on());
                ui.opacity = old;
            }
            let play_key = r.id.with("play-overlay");
            let play_id = ui.make_id(play_key);
            let old = ui.opacity;
            let is_playing = d.plays(c) > 0.;
            ui.opacity *= h.max(ui.ctx.shows_focus(play_id) as u8 as f32);
            let pressed = flat_icon_button(
                ui,
                play_key,
                play_rect,
                if is_playing { Icon::Pause } else { Icon::Play },
                if is_playing { tr("Pause") } else { tr("Play") },
                is_playing,
                1.,
            );
            ui.opacity = old;
            pressed
        });
    }

    pub(super) fn head_text(&mut self, ui: &mut Ui, h: &pages::Head, order: Option<&[usize]>) {
        let uri = h.rows.uri;
        let kind = match uri.split(':').nth(1) {
            Some("album") => tr("Album"),
            Some("artist") => tr("Artist"),
            Some("show") => tr("Podcast"),
            Some("track") => tr("Song"),
            _ => tr("Playlist"),
        };
        let show_cover = self.extra.theme_switch("header-covers");
        let w = ui.available_width();
        let z = if show_cover { (w * 0.16).clamp(112., 140.) } else { 0. };
        let gap = if show_cover { 16. } else { 0. };
        let text_w = (w - z - gap).max(120.);

        let kind_h = 18.;
        let title_size = if text_w >= 540. { 28. } else if text_w >= 340. { 24. } else { 20. };
        let title_layout = clamp(ui, h.title, title_size, Weight::Bold, text_w - if h.verified { 28. } else { 0. }, 2);
        let desc = (!h.text.is_empty() && kind == tr("Playlist")).then(|| clamp(ui, &h.text, 12.5, Weight::Regular, text_w, 2));
        let desc_h = desc.as_ref().map_or(0., |l| l.size.y + 4.);
        let artists_h = if !h.artists.is_empty() { 20. } else { 0. };
        let owner_mixed = h.rows.own.filter(|_| self.mixes(uri)).is_some();
        let owner_h = if owner_mixed || !h.owner.is_empty() || h.members.len() > 1 { 20. } else { 0. };
        let facts_h = if !h.facts.is_empty() { 20. } else { 0. };
        let actions_h = 44.;
        let text_total = kind_h + title_layout.size.y + 6. + desc_h + artists_h + owner_h + facts_h + 12. + actions_h;
        let row_h = text_total.max(z);
        let a = row(ui, row_h);

        if show_cover {
            let cov = sub(a, 0., 0., z, z);
            let icon = if h.liked { Icon::Heart } else { Icon::Music };
            self.hero_cover(ui, cov, h.art, h.round, icon);
            ui.painter().stroke(cov, Corner::Radius(0.), 1., border_inactive());
        }

        let b = rect(a.left() + z + gap, a.top(), text_w, row_h);
        let mut y = b.top();
        text(ui, rect(b.left(), y, text_w, kind_h), kind, 11.5, Weight::Medium, muted_color());
        y += kind_h;

        let title_rect = rect(b.left(), y, text_w - if h.verified { 28. } else { 0. }, title_layout.size.y);
        mark_heading(ui, title_rect, h.title);
        ui.painter().text(vec2(title_rect.left(), title_rect.top()), &title_layout, accent_color());
        if h.verified {
            verified_badge(ui, vec2(title_rect.left() + title_layout.size.x.min(title_rect.width()) + 14., title_rect.center().y), 16.);
        }
        y += title_layout.size.y + 6.;

        if let Some(l) = desc {
            ui.painter().text(vec2(b.left(), y), &l, muted_color());
            y += l.size.y + 4.;
        }

        if !h.artists.is_empty() {
            let t = Track { artists: h.artists.to_vec(), ..Default::default() };
            self.artist_line_in(ui, ui.make_id("text-head-artists"), rect(b.left(), y, text_w, 20.), &t, 12.5, Weight::Bold, text_color());
            y += 20.;
        }

        if owner_mixed {
            let line = rect(b.left(), y, text_w, 20.);
            if let Some(Page::Profile(user)) = self.pages.get(&Route::Profile).cloned().as_deref() {
                let name = if user.display_name.is_empty() { tr("You") } else { &user.display_name };
                let by = tr("Mixed by");
                let intro = ui.ctx.measure(by, 12.5, Weight::Regular).x + 6.;
                text(ui, rect(line.left(), line.top(), intro, 20.), by, 12.5, Weight::Regular, muted_color());
                let nw = ui.ctx.measure(name, 12.5, Weight::Bold).x.min((text_w - intro).max(20.));
                if link_text_ex(ui, "text-mixer", rect(line.left() + intro, line.top(), nw + 1., 20.), name, 12.5, Weight::Bold, text_color()).0 {
                    self.go(Route::User(format!("spotify:user:{}", user.username)));
                }
            }
            y += 20.;
        } else if !h.owner.is_empty() || h.members.len() > 1 {
            self.owner_links(ui, rect(b.left(), y, text_w, 20.), h, 12.5, Weight::Bold, text_color());
            y += 20.;
        }

        if !h.facts.is_empty() {
            let facts = h.facts.join(", ");
            text(ui, rect(b.left(), y, text_w, 20.), &facts, 12.5, Weight::Regular, muted_color());
            y += 20.;
        }

        let act_rect = rect(b.left(), (y + 12.).min(b.bottom() - 32.), text_w, 32.);
        let end = self.actions_text(ui, act_rect, h, order);
        self.v.head_actions = Rect {
            min: vec2((act_rect.left() + end + 8.).min(act_rect.right()), act_rect.top()),
            max: act_rect.max,
        };
        ui.space(12.);
    }

    fn actions_text(&mut self, ui: &mut Ui, a: Rect, h: &pages::Head, order: Option<&[usize]>) -> f32 {
        let (name, uri, raw) = (h.rows.name, h.rows.uri, h.rows.tracks);
        let ordered: Vec<Track>;
        let ts: &[Track] = if let Some(o) = order {
            ordered = o.iter().filter_map(|&i| raw.get(i).cloned()).collect();
            &ordered
        } else {
            raw
        };
        let on = self.audio.is_context_active(uri);
        let mut x = 0.;
        let h_btn = 32.;

        if !ts.is_empty() {
            let playing = on && self.audio.is_playing();
            let play_label = if playing { tr("Pause") } else { tr("Play") };
            let pw = (ui.ctx.measure(play_label, 12.5, Weight::Semibold).x + 28.).max(72.);
            let pr = sub(a, x, 0., pw, h_btn);
            if flat_text_button(ui, "text-head-play", pr, play_label, true, playing) {
                if on { self.toggle(); } else { self.start(name, uri, ts, 0); }
            }
            x += pw + 8.;

            if ts.len() > 1 && !uri.starts_with("spotify:show:") {
                let (i, label) = self.shuffle_look(on);
                let sr = sub(a, x, 0., h_btn, h_btn);
                if flat_icon_button_ex(ui, "text-head-shuffle", sr, i, label, on && self.audio.shuffle, 0.72, true) {
                    if on {
                        self.toggle_shuffle_active();
                    } else if self.mixes(uri) {
                        self.request_mix_action(
                            mixer::MixAction::ShuffleList(name.into(), uri.into(), ts.to_vec(), ui.ctx.frame as usize % ts.len()),
                            ui.ctx,
                        );
                    } else {
                        self.player.set_shuffle(true);
                        self.start(name, uri, ts, ui.ctx.frame as usize % ts.len());
                    }
                }
                x += h_btn + 8.;
            }
        }

        if let Some(kind) = h.saves {
            let saved = self.saved(uri);
            let label = match (matches!(kind, LibraryKind::Artist | LibraryKind::Show), saved) {
                (true, true) => tr("Following|done"),
                (true, false) => tr("Follow"),
                (false, true) => tr("Saved"),
                (false, false) => tr("Save"),
            };
            let sw = (ui.ctx.measure(label, 12.5, Weight::Semibold).x + 24.).max(72.);
            if a.width() >= x + sw + 40. {
                let sr = sub(a, x, 0., sw, h_btn);
                if flat_text_button(ui, "text-head-save", sr, label, false, saved) {
                    let item = LibraryItem { name: name.into(), uri: uri.into(), kind, art: h.art.clone(), ..Default::default() };
                    self.change(ui.ctx, Change::Save(item, !saved));
                }
                x += sw + 8.;
            } else {
                let sr = sub(a, x, 0., h_btn, h_btn);
                let glyph = if saved { Icon::Check } else { Icon::Plus };
                if flat_icon_button_ex(ui, "text-head-save", sr, glyph, label, saved, 0.72, true) {
                    let item = LibraryItem { name: name.into(), uri: uri.into(), kind, art: h.art.clone(), ..Default::default() };
                    self.change(ui.ctx, Change::Save(item, !saved));
                }
                x += h_btn + 8.;
            }
        }

        if let Some(dl_uri) = h.download {
            let dl_uri = canonical_uri(dl_uri);
            let state = match self.download.as_ref().filter(|d| d.uri == dl_uri) {
                Some(d) => DownloadButton::Active {
                    done: d.done,
                    total: d.total,
                    canceling: d.canceling,
                },
                None if self.is_downloaded(&dl_uri) => DownloadButton::Done,
                None => DownloadButton::Idle,
            };
            let kind = match state {
                DownloadButton::Active { .. } => 1u8,
                DownloadButton::Done => 2,
                DownloadButton::Idle => 0,
            };
            if a.width() >= x + h_btn + 40. {
                let dr = sub(a, x, 0., h_btn, h_btn);
                ui.painter().stroke(dr, Corner::Radius(0.), 1., border_inactive());
                if download_button(ui, "text-head-download", dr, state) {
                    match kind {
                        1 => self.cancel_download(ui.ctx, &dl_uri),
                        2 => self.remove_download(ui.ctx, &dl_uri),
                        _ => self.start_download(ui.ctx, &dl_uri),
                    }
                }
                x += h_btn + 8.;
            }
        }

        let mr = sub(a, x, 0., h_btn, h_btn);
        if flat_icon_button_ex(ui, "text-head-more", mr, Icon::Ellipsis, tr("More options"), false, 0.72, true) {
            self.popup(ui.ctx, Menu::Details(uri.into(), name.into(), h.own));
        }
        x + h_btn
    }

    pub(super) fn genre_tiles_text(&mut self, ui: &mut Ui, cards: &[BrowseCard]) {
        let cols = (ui.available_width() / 220.).floor().max(2.) as usize;
        for (i, b) in cells(ui, cards.len(), cols, vec2(8., 8.), 64.) {
            let c = &cards[i];
            let title = i18n::label(&c.title);
            let (r, h) = hit(ui, ("text-genre", &c.uri, &c.title), b, title);
            let focused = ui.ctx.shows_focus(r.id);
            let bar_col = if c.color == 0 { accent_color() } else { Color::hex(c.color) };
            let fill_c = bg().lerp(highlight(), h.max(focused as u8 as f32));
            let stroke_c = border_inactive().lerp(border_active(), h.max(focused as u8 as f32));
            let mut p = ui.painter();
            p.fill(b, Corner::Radius(0.), fill_c);
            p.fill(rect(b.left(), b.top(), 3., b.height()), Corner::Radius(0.), bar_col);
            p.stroke(b, Corner::Radius(0.), 1., stroke_c);
            drop(p);
            text(ui, rect(b.left() + 14., b.top(), (b.width() - 24.).max(16.), b.height()), title, 14., Weight::Bold, text_color());
            if r.clicked() {
                self.open_genre(&c.uri, &c.title);
            }
        }
    }

    pub(super) fn recent_searches_text(&mut self, ctx: &mut Context) {
        const LINE: f32 = 48.;
        let t = ctx.animate_bool(Id::new("recent-searches"), self.v.search_history_open, motion::tune(Move::Menus, Tuning::SNAP));
        if t <= 0.001 && !self.v.search_history_open {
            return;
        }
        let field = self.v.search_rect;
        let items = self.history_items();
        let w = field.width().clamp(320., 520.);
        let top = field.bottom() + 4.;
        let tall = 28. + items.len().max(1) as f32 * LINE + 40. + 16.;
        let x = field.left().clamp(self.look.gap, (ctx.screen.right() - w - self.look.gap).max(self.look.gap));
        let (all, bar) = (ctx.screen, self.v.floating[0]);
        let below = if bar.width() > 1. { bar.top().min(all.bottom()) } else { all.bottom() };
        let most = (all.height() * 0.6).max(96. + 3. * LINE).min((below - top - self.look.gap).max(96.));
        let panel = rect(x, top, w, tall.min(most));
        let open = self.v.search_history_open;
        let mark = ctx.focus_mark();
        let mut rows: Vec<Id> = Vec::new();
        let loading = self.v.history_loading;
        let (mut gone, mut clear, mut browse) = (None, false, false);
        let mut opened: Option<(RecentItem, Rect)> = None;

        text_frame(ctx, "recent-searches", panel, tr("Recent searches"), Order::Window, 8., true, false, t, |ui| {
            ui.enabled = open;
            ui.spacing = 0.;
            if items.is_empty() {
                let a = row(ui, LINE);
                let msg = if loading { tr("Loading…") } else { tr("What you open from the search shows up here") };
                let l = clamp(ui, msg, 13., Weight::Regular, (a.width() - 12.).max(40.), 2);
                ui.painter().text(a.min + vec2(6., 8.), &l, muted_color());
            } else {
                let h = (ui.available_height() - 40.).max(LINE);
                ScrollArea::new().id("recent").height(h).fade(0., 0.).show_rows(ui, LINE, items.len(), |ui, range| {
                    for i in range {
                        let item = &items[i];
                        let b = row(ui, LINE);
                        let title = item_title(&item.uri, &item.title);
                        let (r, _) = hit(ui, ("recent", &item.uri), b, title);
                        rows.push(r.id);
                        let forget = ui.make_id(("forget", &item.uri));
                        let inside = ui.pointer_in(b)
                            || ui.ctx.shows_focus(r.id)
                            || ui.ctx.shows_focus(forget);
                        let h = ui.ctx.animate_bool(r.id.with("inside"), inside, Tuning::SNAP);
                        if h > 0.01 {
                            ui.painter().fill(b, Corner::Radius(0.), highlight().fade(h));
                        }
                        if ui.ctx.shows_focus(r.id) {
                            ui.painter().stroke(b, Corner::Radius(0.), 1., border_active());
                        }
                        let person = item.uri.starts_with("spotify:user:");
                        let art = sub(b, 6., 6., 36., 36.);
                        self.cover(ui, art, &item.art, false, if person { Icon::User } else { Icon::Music });
                        text(ui, sub(b, 50., 6., (b.width() - 88.).max(20.), 19.), title, 13., Weight::Bold, text_color());
                        text(ui, sub(b, 50., 25., (b.width() - 88.).max(20.), 17.), &i18n::subtitle(&item.subtitle), 12., Weight::Regular, muted_color());
                        let old = ui.opacity;
                        ui.opacity *= h;
                        if flat_icon_button(ui, ("forget", &item.uri), sub(b, b.width() - 32., 10., 26., 26.), Icon::Close, tr("Remove from recent searches"), false, 1.) {
                            gone = Some(item.uri.clone());
                        } else if r.clicked() {
                            opened = Some((item.clone(), art));
                        }
                        ui.opacity = old;
                    }
                });
            }
            let a = sub(ui.available(), 0., 8., ui.available_width(), 28.);
            let bw = (ui.ctx.measure(tr("Browse categories"), 12.5, Weight::Semibold).x + 24.).max(120.);
            let cw = (ui.ctx.measure(tr("Clear"), 12.5, Weight::Semibold).x + 24.).max(64.);
            browse = flat_text_button(ui, "text-recent-browse", sub(a, 0., 0., bw, 28.), tr("Browse categories"), false, false);
            clear = !items.is_empty() && flat_text_button(ui, "text-recent-clear", sub(a, bw + 8., 0., cw, 28.), tr("Clear"), false, false);
        });

        if let Some(id) = self.v.search_id.filter(|_| open) {
            let inside = ctx.focus_after(mark, id);
            let i = &ctx.input;
            let outside = i.pressed && i.pointer.is_some_and(|p| !panel.contains(p) && !field.contains(p));
            let left = !self.v.searching && !inside && !i.down && !i.pressed && !i.released;
            if outside || left || !i.focused || self.v.fullscreen {
                self.v.search_history_open = false;
                ctx.request_repaint();
            }
            let step = ctx.input.take_key(Key::Down) as i32 - ctx.input.take_key(Key::Up) as i32;
            let at = rows.iter().position(|r| ctx.shows_focus(*r)).map(|i| i as i32);
            let next = at.or(self.v.searching.then_some(-1)).map(|at| at + step).filter(|_| step != 0);
            match next {
                Some(-1) => ctx.focus_with_keys(id),
                Some(n) => {
                    if let Some(row) = usize::try_from(n).ok().and_then(|n| rows.get(n)) {
                        ctx.focus_with_keys(*row);
                    }
                }
                None => {}
            }
            if inside && (gone.is_some() || clear) {
                ctx.focus_with_keys(id);
            }
        }
        if let Some(uri) = gone {
            self.remove_history_item(&uri);
        }
        if clear {
            self.clear_history();
        }
        if browse {
            ctx.set_focus(None);
            self.go(Route::Search(String::new()));
        }
        if let Some((item, from)) = opened {
            ctx.set_focus(None);
            match Route::link(&item.uri) {
                Some(route) => {
                    let round = item.kind == EntityKind::Artist;
                    if !self.morph_open_overlay(route.clone(), item.art, round, Icon::Music, from) {
                        self.go(route);
                    }
                }
                None => self.go(Route::Search(item.title)),
            }
        }
    }
}
