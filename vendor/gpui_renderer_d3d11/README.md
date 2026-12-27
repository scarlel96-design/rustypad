# Vendored `gpui_renderer_d3d11` 0.3.0 (one-line patch)

This directory is an unmodified copy of the official `gpui_renderer_d3d11`
0.3.0 crate from crates.io (Apache-2.0, see `LICENSE-APACHE`), except for one
line in `src/directx_renderer.rs`:

```diff
-        let comp_target = unsafe { comp_device.CreateTargetForHwnd(hwnd, false) }?;
+        let comp_target = unsafe { comp_device.CreateTargetForHwnd(hwnd, true) }?;
```

## Why

HyperGlass (`rf-glass`, RustyFiles' glass engine) attaches its own
DirectComposition target to the same window with `topmost = false`, so the
glass is composed *behind* GPUI's scene. DirectComposition only allows that
when the window's existing target is `topmost = true`; the official GPUI 0.3.0
renderer created it with `topmost = false`, which made `rf-glass` fail with
`DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED`.

RustyFiles' `rf-gpui` fork carries the same change (documented in its
`FORK.md`: "A window's content is its topmost composition target"). Keeping
this patched copy of the renderer lets rustypad stay on official GPUI 0.3.0
and gpui-component 1.1.0 while making HyperGlass work.

`Cargo.toml` patches the crate through `[patch.crates-io]`. Remove this
vendored copy and the patch once GPUI 0.3.x or newer makes the content target
topmost upstream (or once rustypad moves to an upstream GPUI release that
includes it).
