// `MixinLocalPlayer_common`: the portal's intensity stays zero, so its picture isn't drawn.
fn tw_nausea_overlay(
    w: i32,
    h: i32,
    overlays: &horizon_client::hud_overlays::CameraOverlays,
    scope: &mut f32,
    operation: impl FnOnce(i32, i32, &horizon_client::hud_overlays::CameraOverlays, &mut f32) -> Vec<horizon_client::hud_layout::GuiDraw>,
) -> Vec<horizon_client::hud_layout::GuiDraw> {
    if !mod_tweakeroo_port::flags::disabled(mod_tweakeroo_port::options::dis::NAUSEA_EFFECT) {
        return operation(w, h, overlays, scope);
    }
    let mut without = overlays.clone();
    without.portal = [0.0, 0.0];
    operation(w, h, &without, scope)
}
