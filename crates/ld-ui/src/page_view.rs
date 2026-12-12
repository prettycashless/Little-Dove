//! The page area. On the phone this is the Android System WebView; on
//! the desktop it is only a log for now (there is no web engine wired in
//! for development).

use std::rc::Rc;

pub trait PageView {
    /// Shows a URL.
    fn load(&self, url: &str);
    /// Goes back to the new-tab page.
    fn clear(&self);
}

pub fn open() -> Rc<dyn PageView> {
    #[cfg(target_os = "android")]
    {
        return Rc::new(android::AndroidView::new());
    }
    #[cfg(not(target_os = "android"))]
    {
        Rc::new(desktop::LogView)
    }
}

#[cfg(not(target_os = "android"))]
mod desktop {
    use super::PageView;

    pub struct LogView;

    impl PageView for LogView {
        fn load(&self, url: &str) {
            tracing::info!("would load {url}");
        }

        fn clear(&self) {
            tracing::info!("would show the new-tab page");
        }
    }
}

#[cfg(target_os = "android")]
mod android {
    use std::sync::{Mutex, OnceLock};

    use jni::{
        objects::{GlobalRef, JObject, JValue},
        JavaVM,
    };

    use super::PageView;

    /// Height of the Slint chrome (address line + tab strip + hairlines)
    /// in dp. The WebView is placed just below it.
    const CHROME_DP: i32 = 96;

    struct WebViewHandle {
        vm: JavaVM,
        view: GlobalRef,
    }

    static WEBVIEW: OnceLock<Mutex<Option<WebViewHandle>>> = OnceLock::new();

    fn slot() -> &'static Mutex<Option<WebViewHandle>> {
        WEBVIEW.get_or_init(|| Mutex::new(None))
    }

    pub struct AndroidView;

    impl AndroidView {
        pub fn new() -> Self {
            Self
        }
    }

    fn with_view<T>(f: impl FnOnce(&mut WebViewHandle, &mut jni::JNIEnv) -> T) -> Option<T> {
        let mut guard = slot().lock().ok()?;
        let handle = guard.get_or_insert_with(create)?;
        let mut env = handle.vm.attach_current_thread().ok()?;
        Some(f(handle, &mut env))
    }

    fn create() -> WebViewHandle {
        let context = ndk_context::android_context();
        let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }
            .expect("the Android JVM handle is valid");
        let mut env = vm
            .attach_current_thread()
            .expect("the UI thread can attach to the JVM");

        let activity: &JObject = unsafe { &JObject::from_raw(context.context().cast()) };

        let webview = env
            .new_object(
                "android/webkit/WebView",
                "(Landroid/content/Context;)V",
                &[JValue::Object(activity)],
            )
            .expect("the WebView can be created");
        let webview = env
            .new_global_ref(webview)
            .expect("a global reference can be made");

        // Fill the area below the chrome.
        let density = env
            .call_method(activity, "getResources", "()Landroid/content/res/Resources;", &[])
            .and_then(|resources| {
                env.call_method(
                    &resources.l(),
                    "getDisplayMetrics",
                    "()Landroid/util/DisplayMetrics;",
                    &[],
                )
            })
            .and_then(|metrics| {
                let metrics = metrics.l();
                let density = env.get_field(&metrics, "density", "F")?;
                Ok(density.f().unwrap_or(1.0))
            })
            .unwrap_or(1.0);
        let top_margin = (CHROME_DP as f32 * density) as i32;

        let params = env
            .new_object(
                "android/widget/FrameLayout$LayoutParams",
                "(III)V",
                &[JValue::Int(-1), JValue::Int(-1), JValue::Int(0)],
            )
            .expect("layout params can be created");
        env.set_field(&params, "topMargin", "I", JValue::Int(top_margin))
            .expect("the margin can be set");

        env.call_method(
            activity,
            "addContentView",
            "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
            &[JValue::Object(&webview.as_obj()), JValue::Object(&params)],
        )
        .expect("the WebView is added to the window");

        WebViewHandle { vm, view: webview }
    }

    impl PageView for AndroidView {
        fn load(&self, url: &str) {
            with_view(|handle, env| {
                let url = env.new_string(url).expect("the URL is a valid string");
                env.call_method(
                    handle.view.as_obj(),
                    "loadUrl",
                    "(Ljava/lang/String;)V",
                    &[JValue::Object(&url)],
                )
                .map(|_| ())
                .unwrap_or_else(|err| tracing::error!("could not load {url:?}: {err}"))
            });
        }

        fn clear(&self) {
            with_view(|handle, env| {
                env.call_method(
                    handle.view.as_obj(),
                    "loadUrl",
                    "(Ljava/lang/String;)V",
                    &[JValue::Object(
                        &env.new_string("about:blank").expect("a valid string"),
                    )],
                )
                .ok();
            });
        }
    }
}
