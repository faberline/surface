//! Pure condition evaluation for `Wait.idle`, `Wait.node`, and `Wait.text`
//! (issue #158, O13).
use crate::{Application, Runtime};
use serde::Deserialize;
use serde_json::Value;
use std::fmt;
use surface_devtools_protocol::{ErrorCode, WAIT_DEFAULT_TIMEOUT_MS, WAIT_MAX_TIMEOUT_MS};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeWaitState {
    Present,
    Absent,
    Enabled,
    Disabled,
    Focused,
    InScope,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaitCondition {
    Idle,
    Node {
        id: String,
        state: NodeWaitState,
    },
    Text {
        id: Option<String>,
        equals: Option<String>,
        contains: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitRequest {
    pub condition: WaitCondition,
    pub timeout_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitReason(pub String);

impl WaitReason {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for WaitReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Deserialize)]
struct IdleParams {
    #[serde(default)]
    timeout_ms: Option<u64>,
}

#[derive(Deserialize)]
struct NodeParams {
    id: String,
    state: NodeWaitState,
    #[serde(default)]
    timeout_ms: Option<u64>,
}

#[derive(Deserialize)]
struct TextParams {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    equals: Option<String>,
    #[serde(default)]
    contains: Option<String>,
    #[serde(default)]
    timeout_ms: Option<u64>,
}

fn check_timeout(timeout_ms: Option<u64>, method: &str) -> Result<u64, (ErrorCode, String)> {
    let ms = timeout_ms.unwrap_or(WAIT_DEFAULT_TIMEOUT_MS);
    if !(1..=WAIT_MAX_TIMEOUT_MS).contains(&ms) {
        return Err((
            ErrorCode::InvalidParams,
            format!("{method}: timeout_ms must be between 1 and {WAIT_MAX_TIMEOUT_MS}"),
        ));
    }
    Ok(ms)
}

/// Parse one `Wait.*` request method and params into a validated `WaitRequest`.
pub fn parse_wait_request(
    method: &str,
    params: &Value,
) -> Result<WaitRequest, (ErrorCode, String)> {
    match method {
        "Wait.idle" => {
            let p: IdleParams = serde_json::from_value(params.clone())
                .map_err(|e| (ErrorCode::InvalidParams, format!("{method}: {e}")))?;
            let timeout_ms = check_timeout(p.timeout_ms, method)?;
            Ok(WaitRequest {
                condition: WaitCondition::Idle,
                timeout_ms,
            })
        }
        "Wait.node" => {
            let p: NodeParams = serde_json::from_value(params.clone())
                .map_err(|e| (ErrorCode::InvalidParams, format!("{method}: {e}")))?;
            let timeout_ms = check_timeout(p.timeout_ms, method)?;
            Ok(WaitRequest {
                condition: WaitCondition::Node {
                    id: p.id,
                    state: p.state,
                },
                timeout_ms,
            })
        }
        "Wait.text" => {
            let p: TextParams = serde_json::from_value(params.clone())
                .map_err(|e| (ErrorCode::InvalidParams, format!("{method}: {e}")))?;
            if p.equals.is_none() && p.contains.is_none() {
                return Err((
                    ErrorCode::InvalidParams,
                    "Wait.text: at least one of equals or contains is required".into(),
                ));
            }
            let timeout_ms = check_timeout(p.timeout_ms, method)?;
            Ok(WaitRequest {
                condition: WaitCondition::Text {
                    id: p.id,
                    equals: p.equals,
                    contains: p.contains,
                },
                timeout_ms,
            })
        }
        other => Err((ErrorCode::UnknownMethod, format!("unknown method {other}"))),
    }
}

fn text_matches(candidate: &str, equals: Option<&str>, contains: Option<&str>) -> bool {
    let eq_ok = equals.is_none_or(|expected| candidate == expected);
    let contains_ok = contains.is_none_or(|needle| candidate.contains(needle));
    eq_ok && contains_ok
}

impl<A: Application> Runtime<A> {
    /// Runtime-side idle check: empty message queue, `needs_frame() == false`,
    /// and a computed layout. The host combines this with its `redraw_pending` flag.
    pub fn is_idle(&self) -> Result<(), WaitReason> {
        let queued = self.queue_len();
        if queued > 0 {
            return Err(WaitReason(format!("queue has {queued} messages")));
        }
        if self.needs_frame() {
            return Err(WaitReason("needs_frame is true".into()));
        }
        if self.computed.is_none() {
            return Err(WaitReason("no layout".into()));
        }
        Ok(())
    }

    /// Evaluate a wait condition against current runtime state plus the host's
    /// `redraw_pending` flag.
    pub fn wait_status(
        &self,
        condition: &WaitCondition,
        redraw_pending: bool,
    ) -> Result<(), WaitReason> {
        match condition {
            WaitCondition::Idle => {
                self.is_idle()?;
                if redraw_pending {
                    return Err(WaitReason("redraw pending".into()));
                }
                Ok(())
            }
            WaitCondition::Node { id, state } => {
                let found = self.dom.by_id(id);
                match state {
                    NodeWaitState::Present => found
                        .map(|_| ())
                        .ok_or_else(|| WaitReason(format!("node {id} is absent"))),
                    NodeWaitState::Absent => match found {
                        None => Ok(()),
                        Some(_) => Err(WaitReason(format!("node {id} is still present"))),
                    },
                    NodeWaitState::Enabled => {
                        let Some(node_id) = found else {
                            return Err(WaitReason(format!("node {id} is absent")));
                        };
                        let disabled = self
                            .dom
                            .get(node_id)
                            .map(|n| n.is_disabled())
                            .unwrap_or(false);
                        if disabled {
                            Err(WaitReason(format!("node {id} is present but disabled")))
                        } else {
                            Ok(())
                        }
                    }
                    NodeWaitState::Disabled => {
                        let Some(node_id) = found else {
                            return Err(WaitReason(format!("node {id} is absent")));
                        };
                        let disabled = self
                            .dom
                            .get(node_id)
                            .map(|n| n.is_disabled())
                            .unwrap_or(false);
                        if disabled {
                            Ok(())
                        } else {
                            Err(WaitReason(format!("node {id} is present but enabled")))
                        }
                    }
                    NodeWaitState::Focused => {
                        if found.is_none() {
                            return Err(WaitReason(format!("node {id} is absent")));
                        }
                        if self.focused.as_deref() == Some(id.as_str()) {
                            Ok(())
                        } else {
                            Err(WaitReason(format!("node {id} is present but not focused")))
                        }
                    }
                    NodeWaitState::InScope => {
                        let Some(node_id) = found else {
                            return Err(WaitReason(format!("node {id} is absent")));
                        };
                        if self.in_scope(node_id) {
                            Ok(())
                        } else {
                            Err(WaitReason(format!(
                                "node {id} is present but outside active scope"
                            )))
                        }
                    }
                }
            }
            WaitCondition::Text {
                id,
                equals,
                contains,
            } => {
                let check_node = |_node_id: surface::NodeId, node: &surface::Node| -> bool {
                    if text_matches(node.name(), equals.as_deref(), contains.as_deref()) {
                        return true;
                    }
                    if let Some(editor) = node.stable_id().and_then(|id| self.editors.get(id)) {
                        let hidden = node
                            .input_hints()
                            .is_some_and(|h| h.password == surface::PasswordMode::Hidden);
                        if !hidden
                            && text_matches(
                                &editor.display_value(),
                                equals.as_deref(),
                                contains.as_deref(),
                            )
                        {
                            return true;
                        }
                    }
                    if let Some(text) = node.text_value() {
                        if text_matches(text, equals.as_deref(), contains.as_deref()) {
                            return true;
                        }
                    }
                    false
                };
                if let Some(target_id) = id {
                    let Some(node_id) = self.dom.by_id(target_id) else {
                        return Err(WaitReason(format!("node {target_id} is absent")));
                    };
                    let Ok(node) = self.dom.get(node_id) else {
                        return Err(WaitReason(format!("node {target_id} is absent")));
                    };
                    if check_node(node_id, node) {
                        Ok(())
                    } else {
                        Err(WaitReason(format!(
                            "node {target_id} text did not match (name={:?})",
                            node.name()
                        )))
                    }
                } else {
                    for (node_id, node) in self.dom.iter() {
                        if check_node(node_id, node) {
                            return Ok(());
                        }
                    }
                    Err(WaitReason("no node matched requested text".into()))
                }
            }
        }
    }
}
