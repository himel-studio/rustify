use super::*;

pub const SETTINGS: &[appearance::Setting] = &[];

impl Desk {
    pub(super) fn text_layout(&mut self, ctx: &mut Context) {
        self.spotify_layout(ctx);
    }
}
