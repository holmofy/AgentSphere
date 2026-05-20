//! summer-rs 组件注册

use summer::component;

use crate::auth_state::AuthState;

#[component]
fn auth_state_bean() -> AuthState {
    AuthState::default()
}
