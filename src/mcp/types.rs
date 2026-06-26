use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Deserialize)]
pub struct CreateSessionArgs {
    pub command: Option<Vec<String>>,
    #[serde(rename = "enableWebServer")]
    pub enable_web_server: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CreateSessionResult {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub message: String,
    #[serde(rename = "webServerEnabled")]
    pub web_server_enabled: bool,
    #[serde(rename = "webServerUrl")]
    pub web_server_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SendKeysArgs {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub keys: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct TakeSnapshotArgs {
    #[serde(rename = "sessionId")]
    pub session_id: String,
}

#[derive(Debug, Serialize)]
pub struct SnapshotResult {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub snapshot: String,
}

#[derive(Debug, Deserialize)]
pub struct ExecuteCommandArgs {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub command: String,
}

#[derive(Debug, Deserialize)]
pub struct CloseSessionArgs {
    #[serde(rename = "sessionId")]
    pub session_id: String,
}

#[derive(Debug, Deserialize)]
pub struct ResizeSessionArgs {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub cols: u16,
    pub rows: u16,
}

#[derive(Debug, Deserialize)]
pub struct SendMouseArgs {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    /// One of: move | down | up | click | dblclick | wheel.
    pub action: String,
    /// 0-based column. Required for move/click/dblclick; optional otherwise
    /// (reuses the session's current pointer position).
    pub x: Option<u16>,
    /// 0-based row. Required for move/click/dblclick; optional otherwise.
    pub y: Option<u16>,
    /// left | middle | right (default left). Ignored for wheel.
    pub button: Option<String>,
    /// up | down — wheel scroll direction (default down). Wheel only.
    pub direction: Option<String>,
    /// Number of wheel notches (default 1). Wheel only.
    pub count: Option<u16>,
    pub shift: Option<bool>,
    pub alt: Option<bool>,
    pub ctrl: Option<bool>,
}

// Schema generation functions
pub fn create_session_schema() -> Value {
    let default_command = if cfg!(windows) {
        "[\"powershell.exe\"]"
    } else {
        "[\"bash\"]"
    };

    json!({
        "type": "object",
        "properties": {
            "command": {
                "type": "array",
                "items": {"type": "string"},
                "description": format!("Command to run in the terminal (default: {})", default_command)
            },
            "enableWebServer": {
                "type": "boolean",
                "description": "Enable HT web server for live terminal preview (default: false)"
            }
        },
        "additionalProperties": false
    })
}

pub fn send_keys_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "sessionId": {
                "type": "string",
                "description": "HT session ID"
            },
            "keys": {
                "type": "array",
                "items": {"type": "string"},
                "description": "Array of keys to send (can include text and special keys like \"Enter\", \"Down\", etc.)"
            }
        },
        "required": ["sessionId", "keys"],
        "additionalProperties": false
    })
}

pub fn take_snapshot_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "sessionId": {
                "type": "string",
                "description": "HT session ID"
            }
        },
        "required": ["sessionId"],
        "additionalProperties": false
    })
}

pub fn execute_command_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "sessionId": {
                "type": "string",
                "description": "HT session ID"
            },
            "command": {
                "type": "string",
                "description": "Command to execute in the terminal"
            }
        },
        "required": ["sessionId", "command"],
        "additionalProperties": false
    })
}

pub fn list_sessions_schema() -> Value {
    json!({
        "type": "object",
        "properties": {},
        "additionalProperties": false
    })
}

pub fn close_session_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "sessionId": {
                "type": "string",
                "description": "HT session ID to close"
            }
        },
        "required": ["sessionId"],
        "additionalProperties": false
    })
}

pub fn resize_session_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "sessionId": {
                "type": "string",
                "description": "HT session ID"
            },
            "cols": {
                "type": "integer",
                "minimum": 1,
                "maximum": 65535,
                "description": "New terminal width in columns"
            },
            "rows": {
                "type": "integer",
                "minimum": 1,
                "maximum": 65535,
                "description": "New terminal height in rows"
            }
        },
        "required": ["sessionId", "cols", "rows"],
        "additionalProperties": false
    })
}

pub fn send_mouse_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "sessionId": {
                "type": "string",
                "description": "HT session ID"
            },
            "action": {
                "type": "string",
                "enum": ["move", "down", "up", "click", "dblclick", "wheel"],
                "description": "Mouse action. 'click'/'dblclick' emit press+release; 'down'/'up' use the current pointer position if x/y are omitted; 'wheel' scrolls."
            },
            "x": {
                "type": "integer",
                "minimum": 0,
                "description": "0-based column. Required for move/click/dblclick; defaults to current pointer column otherwise."
            },
            "y": {
                "type": "integer",
                "minimum": 0,
                "description": "0-based row. Required for move/click/dblclick; defaults to current pointer row otherwise."
            },
            "button": {
                "type": "string",
                "enum": ["left", "middle", "right"],
                "description": "Mouse button (default: left). Ignored for 'wheel'."
            },
            "direction": {
                "type": "string",
                "enum": ["up", "down"],
                "description": "Wheel scroll direction (default: down). Only used when action is 'wheel'."
            },
            "count": {
                "type": "integer",
                "minimum": 1,
                "description": "Number of wheel notches (default: 1). Only used when action is 'wheel'."
            },
            "shift": { "type": "boolean", "description": "Hold Shift (default: false)" },
            "alt": { "type": "boolean", "description": "Hold Alt/Option (default: false)" },
            "ctrl": { "type": "boolean", "description": "Hold Control (default: false)" }
        },
        "required": ["sessionId", "action"],
        "additionalProperties": false
    })
}
