use super::*;
use menus::Menu;
use rust_glass::geometry::lerp;
use shell::SLIDE;

pub const SETTINGS: &[appearance::Setting] = &[];

impl Desk {
    pub(super) fn text_layout(&mut self, ctx: &mut Context) {
        let (t, s) = (self.look, ctx.screen);
        let pad = t.gap;
        self.v.library_typing = false;
        let top = if self.v.fullscreen { pad } else { chrome::top_inset(36.) };
        let w = s.width();
        let h = s.height();

        let mix_editor = self.mixer.editor.is_some();
        let (mix_t, mix_full) = if mix_editor { self.mix_panel_motion(ctx) } else { (0., 0.) };
        let alone = mix_editor && mix_full >= 0.999;

        let side_open = !mix_editor && self.v.pane != Pane::None;
        if side_open {
            self.v.last_pane = self.v.pane;
        }
        let slide = |ctx: &mut Context, name: &str, on: bool| {
            ctx.animate_bool(Id::new(name), on, SLIDE).clamp(0., 1.)
        };
        let pane_t = slide(ctx, "text-drawer", side_open);
        let compact_target = w < 1010. || self.v.rail || self.extra.compact;
        let fold = slide(ctx, "library-fold", compact_target);
        let narrow = fold > 0.5;
        let expand = shell::player_slide(ctx, self.v.expanded);
        let chrome = (1. - expand).clamp(0., 1.);

        let wide_sw = t.side.clamp(210., 320.);
        let sw = lerp(wide_sw, 56., fold);
        let bh = 84.;
        let bar = rect(pad, h - pad - bh, (w - pad * 2.).max(200.), bh);
        let side_h = (bar.top() - pad - top).max(160.);
        let side = rect(pad, top, sw, side_h);
        let left = side.right() + pad;

        let pw = (w * 0.28).clamp(314., 460.);
        let dock_drawer = pane_t > 0.001 && (w - left - pw - pad * 2.) >= 360.;
        let drawer_rect = if pane_t > 0.001 {
            let x = lerp(w + pad, w - pad - pw, pane_t);
            rect(x, top, pw, (bar.top() - pad - top).max(120.))
        } else {
            Rect::default()
        };

        let place = self.mix_place(s, side.right(), (top, bar.top() - pad), mix_t, mix_full);
        let main_right = if mix_editor && !alone {
            (place.docked.left() - pad).max(left + 200.)
        } else if dock_drawer {
            (drawer_rect.left() - pad).max(left + 200.)
        } else {
            w - pad
        };
        let main_frame = rect(left, top, (main_right - left).max(200.), (bar.top() - pad - top).max(120.));

        self.v.floating = [
            bar,
            drawer_rect,
            Rect::default(),
            Rect::default(),
            if mix_editor { place.now } else { Rect::default() },
        ];
        self.dj.anchor = dj::NOWHERE;

        if chrome > 0.001 && !alone {
            let pages_h = (if side.height() < 490. { 212f32 } else { 242f32 }).min(side.height());
            let pages_rect = rect(side.left(), side.top(), side.width(), pages_h);
            text_frame(ctx, "pages", pages_rect, tr("Pages"), Order::Bar, 8., false, chrome, |ui| {
                self.side_pages_text(ui, narrow);
            });

            let lib_top = pages_rect.bottom() + pad;
            let lib_h = side.bottom() - lib_top;
            if lib_h >= 60. {
                let lib_rect = rect(side.left(), lib_top, side.width(), lib_h);
                text_frame(ctx, "library", lib_rect, tr("Library"), Order::Bar, 8., false, chrome, |ui| {
                    self.side_library_text(ui, narrow);
                });
                self.library_drop_target(ctx, lib_rect, 0.);
            }
        }

        if !alone && expand < 0.999 {
            text_frame(ctx, "main", main_frame, tr("Main"), Order::Content, 0., false, chrome, |ui| {
                let tb = rect(
                    main_frame.left() + 14.,
                    main_frame.top() + 10.,
                    (main_frame.width() - 28.).max(120.),
                    32.,
                );
                self.toolbar_text(ui, tb);
            });
            let body = rect(
                main_frame.left() + 14.,
                main_frame.top() + 46.,
                (main_frame.width() - 28.).max(160.),
                (main_frame.height() - 54.).max(60.),
            );
            self.content(ctx, body, (1. - expand * 2.).max(0.), (4., 16.), (4., 16.), (0., 0.), 1., 0.);
            self.v.page_targets = self.v.right_targets.len();
        } else {
            self.v.page_targets = 0;
        }

        if mix_editor && mix_t > 0.001 && expand < 0.999 {
            if mix_full < 0.001 && mix_t >= 0.999 {
                self.mix_edge(ctx, &place);
            }
            text_frame(ctx, "mix-panel", place.now, tr("Mix"), Order::Window, 10., false, mix_t, |ui| {
                ui.clip = ui.clip.intersect(place.now.shrink(1.));
                self.mix_panel(ui);
            });
        }

        if chrome > 0.001 {
            text_frame(ctx, "player", bar, tr("Playing"), Order::Bar, 0., false, chrome, |ui| {
                self.bar_text(ui, bar);
            });
        }

        if expand > 0.001 {
            ctx.background().fill(s, Corner::Radius(0.), css::text_bg().fade(expand));
            let area = Rect {
                min: vec2(pad + 12., top + 8.),
                max: vec2(w - pad - 12., h - pad - 8.),
            };
            self.stage(ctx, area, area, expand);
        }

        if pane_t > 0.001 && expand < 0.999 {
            let frame_title = match self.v.last_pane {
                Pane::Queue => tr("Queue"),
                Pane::Lyrics => tr("Lyrics"),
                Pane::Connect => tr("Devices"),
                Pane::AudioOutput => tr("Audio output"),
                Pane::Details => tr("Now Playing"),
                Pane::None => tr("Sidebar"),
            };
            text_frame(ctx, "drawer", drawer_rect, frame_title, Order::Window, 12., false, pane_t, |ui| {
                self.inspector(ui);
            });
        }

        self.recent_searches(ctx);
        self.library_menu(ctx);
        self.more_menu(ctx, w);
        self.key_menu(ctx);
        self.leave_mix(ctx);
    }

    fn side_pages_text(&mut self, ui: &mut Ui, narrow: bool) {
        let a = ui.available();
        let items: [(Icon, &str, Route, bool); 8] = [
            (Icon::Home, "Home", Route::home(), false),
            (Icon::Search, "Search", Route::Search(String::new()), true),
            (Icon::Books, "Your Library", Route::library(), false),
            (Icon::Heart, "Liked Songs", Route::item(LIKED), false),
            (Icon::Clock, "Recents", Route::Recents(0), false),
            (Icon::Folder, "Local files", Route::Files, false),
            (Icon::Palette, "Themes", Route::Themes, false),
            (Icon::Gear, "Settings", Route::Settings, false),
        ];
        let step = ((a.height() - 4.) / items.len() as f32).clamp(22., 28.5);
        for (idx, (ic, key, route, focus_search)) in items.into_iter().enumerate() {
            let y = a.top() + 2. + idx as f32 * step;
            let r = rect(a.left(), y, a.width(), (step - 1.).max(20.));
            let active = match &route {
                Route::Search(_) => matches!(self.route, Route::Search(_)),
                Route::Recents(_) => matches!(self.route, Route::Recents(_)),
                Route::Themes => matches!(self.route, Route::Themes | Route::Theme(_)),
                _ => self.route == route,
            };
            if self.nav_text(ui, ("nav", idx), r, ic, tr(key), active, narrow) {
                if focus_search {
                    self.v.focus_search = true;
                }
                self.visit(route);
            }
        }
    }

    fn nav_text(&self, ui: &mut Ui, key: impl std::hash::Hash, a: Rect, ic: Icon, label: &str, active: bool, narrow: bool) -> bool {
        let (r, h) = hit(ui, key, a, label);
        let t = ui.ctx.animate_bool(r.id.with("on"), active, Tuning::SNAP);
        let mut p = ui.painter();
        if t.max(h) > 0.01 {
            p.fill(a, Corner::Radius(0.), css::text_highlight().fade(t.max(h)));
        }
        if t > 0.01 {
            p.fill(
                rect(a.left(), a.top() + 3., 2., (a.height() - 6.).max(4.)),
                Corner::Radius(0.),
                css::text_active_accent().fade(t),
            );
        }
        let col = if active {
            css::text_active_accent()
        } else {
            css::text_muted().lerp(css::text_fg(), h)
        };
        let ix = if narrow { a.center().x } else { a.left() + 14. };
        p.icon(vec2(ix, a.center().y), 14., ic, col);
        drop(p);
        if narrow {
            if r.hovered {
                beside(ui, r.id, a, label);
            }
        } else {
            let weight = if active { Weight::Bold } else { Weight::Regular };
            draw_text(
                ui,
                rect(a.left() + 28., a.top(), (a.width() - 32.).max(10.), a.height()),
                label,
                14.,
                weight,
                col,
                false,
            );
        }
        r.clicked()
    }

    fn side_library_text(&mut self, ui: &mut Ui, narrow: bool) {
        let a = ui.available();
        let y = a.top();
        if narrow {
            let cx = a.center().x;
            if icon(ui, "expand-lib", rect(cx - 14., y, 28., 24.), Icon::ChevronRight, tr("Expand Your Library"), false) {
                self.extra.compact = false;
                self.v.rail = false;
                self.save();
            }
            if icon(ui, "create-lib", rect(cx - 14., y + 26., 28., 24.), Icon::Plus, tr("Create playlist or folder"), false) {
                self.popup(ui.ctx, Menu::Create);
            }
        } else {
            ui.painter().icon(vec2(a.left() + 12., y + 12.), 14., Icon::Books, css::text_muted());
            draw_text(
                ui,
                rect(a.left() + 26., y, (a.width() - 82.).max(20.), 24.),
                tr("Your Library"),
                14.,
                Weight::Regular,
                css::text_muted(),
                false,
            );
            if icon(ui, "create-lib", rect(a.right() - 52., y, 24., 24.), Icon::Plus, tr("Create playlist or folder"), false) {
                self.popup(ui.ctx, Menu::Create);
            }
            if icon(ui, "collapse-lib", rect(a.right() - 26., y, 24., 24.), Icon::ChevronLeft, tr("Collapse Your Library"), false) {
                self.extra.compact = true;
                self.v.rail = true;
                self.save();
            }
        }

        let list_top = y + if narrow { 54. } else { 30. };
        ui.painter().fill(
            rect(a.left(), list_top - 3., a.width(), 1.),
            Corner::Radius(0.),
            css::text_border_inactive().fade(0.45),
        );

        let list_rect = rect(a.left(), list_top, a.width(), (a.bottom() - list_top).max(20.));
        let items: Vec<LibraryItem> = match self.pages.get(&Route::library()).map(AsRef::as_ref) {
            Some(Page::Library(lib)) => lib
                .items
                .iter()
                .filter(|i| i.kind != LibraryKind::LikedSongs)
                .cloned()
                .collect(),
            _ => Vec::new(),
        };
        if items.is_empty() {
            if !narrow {
                draw_text(ui, rect(list_rect.left() + 4., list_rect.top() + 6., list_rect.width() - 8., 22.), tr("Loading…"), 13., Weight::Regular, css::text_muted(), false);
            }
            return;
        }
        ui.in_rect("text-lib-list", list_rect, |ui| {
            ui.clip = ui.clip.intersect(list_rect);
            ui.spacing = 1.;
            ScrollArea::new().id("text-lib").show_rows(ui, 32., items.len(), |ui, range| {
                for idx in range {
                    let i = &items[idx];
                    let b = row(ui, 32.);
                    let title = item_title(&i.uri, &i.name);
                    let route = library::item_route(i);
                    let active = route.as_ref().is_some_and(|x| x.uri() == self.route.uri());
                    let plays = self.audio.is_context_active(route.as_ref().map_or(&i.uri, |r| r.uri()));
                    self.v.right_targets.push((b, Menu::library_item(i)));
                    let (r, h) = hit(ui, ("text-lib-item", &i.uri), b, title);
                    let t = ui.ctx.animate_bool(r.id.with("on"), active, Tuning::SNAP);
                    let mut p = ui.painter();
                    if t.max(h) > 0.01 {
                        p.fill(b, Corner::Radius(0.), css::text_highlight().fade(t.max(h)));
                    }
                    if t > 0.01 {
                        p.fill(
                            rect(b.left(), b.top() + 3., 2., (b.height() - 6.).max(4.)),
                            Corner::Radius(0.),
                            css::text_active_accent().fade(t),
                        );
                    }
                    drop(p);
                    let art_rect = if narrow {
                        rect(b.center().x - 12., b.top() + 4., 24., 24.)
                    } else {
                        rect(b.left() + 6., b.top() + 4., 24., 24.)
                    };
                    if i.kind == LibraryKind::Folder {
                        let mut p = ui.painter();
                        p.fill(art_rect, Corner::Radius(0.), css::text_highlight());
                        p.stroke(art_rect, Corner::Radius(0.), 1., css::text_border_inactive().fade(0.45));
                        p.icon(art_rect.center(), 16., Icon::Folder, css::text_muted());
                    } else {
                        let fb = match i.kind {
                            LibraryKind::Artist => Icon::User,
                            LibraryKind::Show | LibraryKind::YourEpisodes | LibraryKind::Episode => Icon::Mic,
                            _ => Icon::Music,
                        };
                        self.cover(ui, art_rect, &i.art, false, fb);
                    }
                    if narrow {
                        if r.hovered {
                            beside(ui, r.id, b, title);
                        }
                    } else {
                        let col = if active || plays { css::text_active_accent() } else { css::text_fg() };
                        draw_text(
                            ui,
                            rect(b.left() + 36., b.top(), (b.width() - 40.).max(10.), b.height()),
                            title,
                            14.,
                            Weight::Bold,
                            col,
                            false,
                        );
                    }
                    if r.clicked() {
                        if let Some(route) = route {
                            self.visit(route);
                        }
                    } else if r.secondary_clicked {
                        self.popup(ui.ctx, Menu::library_item(i));
                    }
                }
            });
        });
    }

    fn toolbar_text(&mut self, ui: &mut Ui, a: Rect) {
        let y = a.center().y;
        let can_back = !self.v.past.is_empty();
        let can_fwd = !self.v.forward.is_empty();
        for (i, ic, label, on) in [
            (0., Icon::ChevronLeft, "Back", can_back),
            (30., Icon::ChevronRight, "Forward", can_fwd),
        ] {
            let b = rect(a.left() + i, y - 14., 26., 28.);
            if !on {
                ui.painter().icon(b.center(), 15., ic, css::text_border_inactive());
            } else if icon(ui, label, b, ic, tr(label), false) {
                if i == 0. { self.history_back() } else { self.history_forward() }
            }
        }

        let search_w = (a.width() - 128.).clamp(140., 360.);
        let search_rect = rect(a.right() - 38. - search_w, y - 15., search_w, 30.);
        let hint = if search_w < 260. { tr("Search") } else { tr("Search or paste a link") };
        ui.in_rect("text-search", search_rect, |ui| {
            self.search_box(ui, search_w, hint);
        });

        let me_rect = rect(a.right() - 28., y - 14., 28., 28.);
        self.me(ui, me_rect);
    }

    fn bar_text(&mut self, ui: &mut Ui, a: Rect) {
        let w = a.width();
        let row_top = a.top() + 12.;
        let cy = row_top + 20.;
        let small = w < 920.;
        let speaking = self.audio.now_playing.as_ref().is_some_and(|t| t.narration.is_some());
        if speaking {
            self.v.seek = None;
        }

        let cx = a.center().x;
        let controls_left = cx - 98.;
        let controls_right = cx + 98.;

        let cover_rect = rect(a.left() + 12., row_top + 2., 36., 36.);
        let text_left = cover_rect.right() + 10.;
        let max_left_w = (controls_left - text_left - 12.).max(40.);

        if let Some(t) = self.audio.now_playing.clone() {
            self.now_cover(ui, cover_rect);
            let (cr, ch) = hit(ui, "text-expand-cover", cover_rect, tr("Expand player"));
            if ch > 0.01 {
                ui.painter().fill(cover_rect, Corner::Radius(0.), Color::black(0.45 * ch));
                ui.painter().icon(cover_rect.center(), 15., Icon::ArrowsOut, css::text_fg().fade(ch));
            }
            if cr.clicked() {
                self.expand_player();
            } else if cr.secondary_clicked {
                self.song_menu(ui.ctx);
            }

            let show_like = !small && t.narration.is_none() && !local_files::is_local_uri(&t.uri);
            let title_str = item_title(&t.uri, &t.title);
            let title_w = ui.ctx.measure(title_str, 14., Weight::Bold).x;
            let artist_w = ui.ctx.measure(&t.artist_names, 13.5, Weight::Regular).x + if t.explicit { 21. } else { 0. };
            let content_w = title_w.max(artist_w).min(if show_like { (max_left_w - 38.).max(32.) } else { max_left_w });
            let tw = content_w.max(32.);

            let title_rect = rect(text_left, row_top, tw, 20.);
            let (tr_res, th) = hit(ui, "text-bar-title", title_rect, title_str);
            draw_text(
                ui,
                title_rect,
                title_str,
                14.,
                Weight::Bold,
                css::text_fg().lerp(css::text_active_accent(), th),
                false,
            );
            if tr_res.clicked() {
                self.expand_player();
            } else if tr_res.secondary_clicked {
                self.song_menu(ui.ctx);
            }

            let mut low = rect(text_left, row_top + 19., tw, 19.);
            if t.explicit {
                let off = explicit_badge(ui, rect(low.left(), low.top(), 18., low.height()));
                low = rect(low.left() + off, low.top(), (low.width() - off).max(10.), low.height());
            }
            self.artist_line(ui, ui.make_id("text-bar-by"), low, &t, 13.5);

            if show_like {
                let like_rect = rect(text_left + content_w + 10., row_top + 6., 28., 28.);
                let liked = self.saved(&t.uri);
                if icon(ui, "text-bar-like", like_rect, Icon::Heart, if liked { tr("Remove from Liked Songs") } else { tr("Save to Liked Songs") }, liked) {
                    self.like(ui.ctx, &t);
                }
            }
        } else {
            self.cover(ui, cover_rect, &ImageSet::default(), false, Icon::Heart);
            draw_text(ui, rect(text_left, row_top + 1., max_left_w, 19.), tr("Liked Songs"), 13., Weight::Bold, css::text_fg(), false);
            draw_text(ui, rect(text_left, row_top + 20., max_left_w, 18.), tr("Ready to play"), 12., Weight::Regular, css::text_muted(), false);
        }

        let audio = self.audio.clone();
        let play_rect = Rect::from_center_size(vec2(cx, cy), vec2(32., 28.));
        let loading = audio.audio_loading || self.v.pending_play.is_some();
        if loading {
            ui.in_rect("text-play-wait", play_rect, |ui| {
                ui.add(Spinner::new().size(15.).color(css::text_active_accent()));
            });
        } else if icon(
            ui,
            "text-play",
            play_rect,
            if audio.is_playing() { Icon::Pause } else { Icon::Play },
            if audio.is_playing() { tr("Pause") } else { tr("Play") },
            audio.is_playing(),
        ) {
            self.toggle();
        }

        let dj = audio.context_uri == rustify_core::dj::URI;
        let speaks = audio.now_playing.as_ref().is_some_and(|t| t.narration.is_some());
        let (shuffle_ic, shuffle_lbl) = self.shuffle_look(true);
        let (repeat_ic, repeat_lbl) = match audio.repeat {
            _ if dj => (Icon::Music, tr("Skip speech")),
            RepeatMode::Off => (Icon::Repeat, tr("Repeat is off")),
            RepeatMode::Context => (Icon::Repeat, tr("Repeating all")),
            RepeatMode::Track => (Icon::RepeatOne, tr("Repeating this song")),
        };
        for (dx, ic, label, on, shown) in [
            (-76f32, shuffle_ic, shuffle_lbl, audio.shuffle, !dj),
            (-38., Icon::SkipBack, tr("Previous"), false, true),
            (38., Icon::SkipForward, tr("Next"), false, true),
            (76., repeat_ic, repeat_lbl, !dj && audio.repeat != RepeatMode::Off, !dj || speaks),
        ] {
            if shown && icon(ui, ("text-ctrl", dx as i32), Rect::from_center_size(vec2(cx + dx, cy), vec2(28., 28.)), ic, label, on) {
                match ic {
                    Icon::Shuffle | Icon::SmartShuffle => self.toggle_shuffle_active(),
                    Icon::SkipBack => self.skip(-1),
                    Icon::SkipForward => self.skip(1),
                    Icon::Music => self.dj_skip_speech(ui.ctx),
                    _ => self.cycle_repeat_active(),
                }
            }
        }

        let right_edge = a.right() - 12.;
        let avail_right = (right_edge - controls_right).max(60.);
        let exp_rect = rect(right_edge - 28., cy - 14., 28., 28.);
        if icon(
            ui,
            "text-expand",
            exp_rect,
            if self.v.expanded { Icon::ArrowsIn } else { Icon::ArrowsOut },
            tr("Expand player"),
            self.v.expanded,
        ) {
            self.expand_player();
        }

        let more_rect = rect(exp_rect.left() - 32., cy - 14., 28., 28.);
        let show_details = !small && avail_right >= 310.;
        let aux_count = if show_details { 4 } else { 3 };
        let aux_w = aux_count as f32 * 30.;
        let vol_w = (avail_right - 66. - aux_w - 14.).clamp(28., 116.);
        let show_vol = avail_right >= 160.;
        self.more_button(ui, more_rect, show_vol && vol_w > 54.);

        let mut right_cursor = more_rect.left() - 6.;
        if show_vol {
            let vol_rect = rect(right_cursor - vol_w, cy - 14., vol_w, 28.);
            self.volume(ui, vol_rect);
            right_cursor = vol_rect.left() - 8.;
        }

        let aux_buttons: [(bool, Icon, &str, Pane); 4] = [
            (true, Icon::Connect, "Devices", Pane::Connect),
            (true, Icon::MusicQueue, "Queue", Pane::Queue),
            (true, Icon::Lyrics, "Lyrics", Pane::Lyrics),
            (show_details, Icon::TrackDetails, "Song details", Pane::Details),
        ];
        for (shown, ic, label, pane) in aux_buttons {
            if !shown || right_cursor - 28. < controls_right + 4. {
                continue;
            }
            let b = rect(right_cursor - 28., cy - 14., 28., 28.);
            if icon(ui, ("text-aux", label), b, ic, tr(label), self.v.pane == pane) {
                self.flip(pane);
            }
            right_cursor = b.left() - 2.;
        }

        if self.dj_access == Some(true) && right_cursor - 30. >= controls_right + 4. {
            self.dj_button(ui, rect(right_cursor - 30., cy - 14., 28., 28.));
        }

        if !speaking {
            let prog_rect = rect(a.left() + 12., a.bottom() - 25., (w - 24.).max(40.), 20.);
            self.progress(ui, prog_rect);
        }
    }
}
