/// Base Mini App Integration Component
/// Handles SDK initialization and context management

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiniAppReadyState {
    pub is_ready: bool,
    pub fid: Option<u64>,
    pub username: Option<String>,
    pub primary_address: Option<String>,
    pub error: Option<String>,
}

/// Context for sharing Mini App state across the app
#[derive(Clone)]
pub struct BaseAppContextValue {
    pub state: RwSignal<MiniAppReadyState>,
}

/// Component that initializes the Base Mini App SDK
#[component]
pub fn BaseAppInitializer(children: Children) -> impl IntoView {
    let state = RwSignal::new(MiniAppReadyState {
        is_ready: false,
        fid: None,
        username: None,
        primary_address: None,
        error: None,
    });

    let context = BaseAppContextValue { state };

    // Initialize SDK on mount
    Effect::new(move || {
        // This will run once when component mounts
        let state_clone = state;
        
        // Initialize the Farcaster Mini App SDK
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen_futures::spawn_local;
            use web_sys::window;

            spawn_local(async move {
                if let Some(win) = window() {
                    // Check if SDK is available in the window object
                    if let Some(sdk_obj) = win.get("sdk") {
                        // Get the actions object
                        if let Ok(actions) = js_sys::Reflect::get(&sdk_obj, &"actions".into()) {
                            // Call sdk.actions.ready() to signal app is ready
                            if let Ok(ready_fn) = js_sys::Reflect::get(&actions, &"ready".into()) {
                                if let Ok(promise) = js_sys::Reflect::apply(
                                    ready_fn.dyn_ref::<js_sys::Function>().unwrap(),
                                    &actions,
                                    &js_sys::Array::new(),
                                ) {
                                    // Wait for the promise to resolve
                                    let _result = wasm_bindgen_futures::JsFuture::from(
                                        js_sys::Promise::resolve(&promise),
                                    )
                                    .await;
                                    
                                    web_sys::console::log_1(
                                        &"✓ iL3-MuziK Mini App ready signal sent!".into(),
                                    );
                                }
                            }

                            // Get user context from SDK
                            if let Ok(context_fn) = js_sys::Reflect::get(&sdk_obj, &"context".into())
                            {
                                if let Ok(context_obj) =
                                    js_sys::Reflect::apply(
                                        context_fn.dyn_ref::<js_sys::Function>().unwrap(),
                                        &sdk_obj,
                                        &js_sys::Array::new(),
                                    ) {
                                    // Extract user info from context
                                    if let Ok(fid) = js_sys::Reflect::get(&context_obj, &"fid".into())
                                    {
                                        let fid_val =
                                            fid.as_f64().map(|f| f as u64);
                                        
                                        if let Ok(username) =
                                            js_sys::Reflect::get(&context_obj, &"username".into())
                                        {
                                            let username_val =
                                                username.as_string();
                                            
                                            if let Ok(addresses) = js_sys::Reflect::get(
                                                &context_obj,
                                                &"verifiedAddresses".into(),
                                            ) {
                                                let primary_address =
                                                    addresses
                                                        .dyn_ref::<js_sys::Array>()
                                                        .and_then(|arr| {
                                                            arr.get(0).as_string()
                                                        });

                                                state_clone.set(MiniAppReadyState {
                                                    is_ready: true,
                                                    fid: fid_val,
                                                    username: username_val,
                                                    primary_address,
                                                    error: None,
                                                });

                                                web_sys::console::log_1(
                                                    &format!(
                                                        "✓ iL3-MuziK initialized for FID: {:?}",
                                                        fid_val
                                                    )
                                                    .into(),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        // SDK not available - likely not running in Base Mini App context
                        state_clone.set(MiniAppReadyState {
                            is_ready: false,
                            fid: None,
                            username: None,
                            primary_address: None,
                            error: Some(
                                "Not running in Base Mini App context. Test locally or deploy to Base."
                                    .to_string(),
                            ),
                        });
                        web_sys::console::log_1(
                            &"⚠ SDK not available - app must run in Base Mini App context".into(),
                        );
                    }
                }
            });
        }
    });

    let context_provider = provide_context(context);

    view! {
        <div class="base-app-initializer">
            {children()}
        </div>
    }
}

/// Hook to access Base Mini App context
pub fn use_base_app() -> Option<BaseAppContextValue> {
    use_context::<BaseAppContextValue>()
}

/// Component that displays Mini App status
#[component]
pub fn MiniAppStatus() -> impl IntoView {
    let context = use_base_app();

    let status_text = move || {
        if let Some(ctx) = context {
            let state = ctx.state.get();
            if state.is_ready {
                format!("Connected as {}", state.username.clone().unwrap_or("User".to_string()))
            } else if let Some(error) = state.error {
                format!("Error: {}", error)
            } else {
                "Initializing...".to_string()
            }
        } else {
            "Mini App context not available".to_string()
        }
    };

    view! {
        <div class="mini-app-status">
            <span class="status-text">{status_text}</span>
        </div>
    }
}

/// Component that displays user information from Farcaster
#[component]
pub fn FarcasterUserInfo() -> impl IntoView {
    let context = use_base_app();

    let user_info = move || {
        if let Some(ctx) = context {
            let state = ctx.state.get();
            if state.is_ready {
                view! {
                    <div class="farcaster-info">
                        {state.username.as_ref().map(|username| {
                            view! {
                                <div class="info-row">
                                    <label>"Username:"</label>
                                    <span>{username}</span>
                                </div>
                            }
                        })}
                        {state.fid.as_ref().map(|fid| {
                            view! {
                                <div class="info-row">
                                    <label>"Farcaster ID:"</label>
                                    <span>{fid}</span>
                                </div>
                            }
                        })}
                        {state.primary_address.as_ref().map(|address| {
                            view! {
                                <div class="info-row">
                                    <label>"Address:"</label>
                                    <span class="address">{address}</span>
                                </div>
                            }
                        })}
                    </div>
                }
                .into_view()
            } else {
                view! {
                    <div class="loading">"Loading user info..."</div>
                }
                .into_view()
            }
        } else {
            view! {
                <div class="no-context">"Not running as Mini App"</div>
            }
            .into_view()
        }
    };

    view! {
        <div class="farcaster-user-container">
            {user_info}
        </div>
    }
}

/// Component for launching actions from the Mini App
#[component]
pub fn MiniAppActions(
    on_action: impl Fn(String) + 'static,
) -> impl IntoView {
    view! {
        <div class="mini-app-actions">
            <button
                class="action-btn share-btn"
                on:click=move |_| {
                    on_action("share".to_string());
                }
            >
                "Share on Farcaster"
            </button>
            <button
                class="action-btn transaction-btn"
                on:click=move |_| {
                    on_action("transaction".to_string());
                }
            >
                "Send Transaction"
            </button>
            <button
                class="action-btn link-btn"
                on:click=move |_| {
                    on_action("link_account".to_string());
                }
            >
                "Link Account"
            </button>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mini_app_ready_state_creation() {
        let state = MiniAppReadyState {
            is_ready: false,
            fid: None,
            username: None,
            primary_address: None,
            error: None,
        };
        assert!(!state.is_ready);
    }

    #[test]
    fn test_mini_app_with_user_data() {
        let state = MiniAppReadyState {
            is_ready: true,
            fid: Some(12345),
            username: Some("testuser".to_string()),
            primary_address: Some("0x123...".to_string()),
            error: None,
        };
        assert!(state.is_ready);
        assert_eq!(state.fid, Some(12345));
        assert_eq!(state.username, Some("testuser".to_string()));
    }
}
