//! The web page's renderer (task-360, `docs/web.md` section 7): the query that forces WebGL2
//! and the start error's text. Plain functions, tested natively; `web.rs` uses them.
//!
//! eframe draws the page with wgpu. egui-wgpu asks for WebGPU and WebGL2 and drops WebGPU when
//! `navigator.gpu.requestAdapter()` gives no adapter
//! (`wgpu::util::new_instance_with_webgpu_detection`), so a browser with `navigator.gpu` but no
//! adapter draws with WebGL2 by itself.

/// Whether `query` (`?skin=modern&webgl`, with or without the `?`) has the parameter `webgl`:
/// the page asks wgpu for its GL backend only (WebGL2), for the checks on a browser that has
/// WebGPU.
pub fn webgl_param(query: &str) -> bool {
    query
        .trim_start_matches('?')
        .split('&')
        .any(|p| p == "webgl" || p.starts_with("webgl="))
}

/// The texts of wgpu's errors for a browser that gives the page no renderer: no WebGPU or
/// WebGL2 context for the canvas (wgpu-core's
/// `CreateSurfaceError::FailedToCreateSurfaceForAnyBackend`) or no adapter (wgpu-types'
/// `RequestAdapterError::NotFound`).
const NO_RENDERER: [&str; 2] = [
    "Failed to create surface for any enabled backend",
    "No suitable graphics adapter found",
];

/// The text of the page's error box when eframe could not start (`error` is eframe's). Without
/// a renderer it says the browser gives the page neither WebGPU nor WebGL2; any other error is
/// shown as the renderer's start failure.
pub fn start_error(error: &str) -> String {
    if NO_RENDERER.iter().any(|t| error.contains(t)) {
        format!(
            "this browser cannot draw the panel: it gives the page neither WebGPU nor WebGL2 \
             (is hardware acceleration off?).\n\n{error}"
        )
    } else {
        format!("the page could not start its renderer: {error}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webgl_is_a_parameter_of_its_own() {
        assert!(webgl_param("?webgl"));
        assert!(webgl_param("?skin=modern&webgl"));
        assert!(webgl_param("webgl=1"));
        assert!(!webgl_param(""));
        assert!(!webgl_param("?skin=webgl"));
        assert!(!webgl_param("?webgl2"));
    }

    #[test]
    fn no_surface_or_no_adapter_says_the_browser_cannot_draw() {
        for e in [
            "failed to create wgpu surface: Failed to create surface for any enabled backend: \
             {Gl: InstanceError { message: \"canvas.getContext() returned null\" }}",
            "No suitable graphics adapter found; noop not explicitly enabled",
        ] {
            let t = start_error(e);
            assert!(t.starts_with("this browser cannot draw the panel: "), "{t}");
            assert!(t.ends_with(e), "{t}");
        }
    }

    #[test]
    fn another_error_is_the_renderer_start_failure() {
        let e = "wgpu error: Parent device is lost";
        assert_eq!(
            start_error(e),
            format!("the page could not start its renderer: {e}")
        );
    }
}
