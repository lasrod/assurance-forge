//! What leaves af-mcp, held to its limit (MC7, MF30). af-mcp sizes the answers
//! it makes; the protocol library refuses some requests before af-mcp sees
//! them, and repeats what the agent sent (#1978). Every message passes here.

use std::future::Future;

use rmcp::RoleServer;
use rmcp::model::{ErrorData, JsonRpcMessage};
use rmcp::service::{RxJsonRpcMessage, TxJsonRpcMessage};
use rmcp::transport::{IntoTransport, Transport};
use serde_json::Value;

use crate::{json_bytes, log};

/// How many characters are kept of each text of a refusal over the limit.
const KEPT: usize = 200;

/// `T`, with every refusal it sends held to [`af_agent::ANSWER_BYTES_MAX`].
struct Held<T>(T);

/// stdin and stdout, every refusal written held to the limit.
pub(crate) fn held_stdio() -> impl Transport<RoleServer, Error = std::io::Error> + 'static {
    Held(rmcp::transport::stdio().into_transport())
}

impl<T: Transport<RoleServer>> Transport<RoleServer> for Held<T> {
    type Error = T::Error;

    fn send(
        &mut self,
        mut item: TxJsonRpcMessage<RoleServer>,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send + 'static {
        if json_bytes(&item) >= af_agent::ANSWER_BYTES_MAX
            && let JsonRpcMessage::Error(refused) = &mut item
        {
            shorten(&mut refused.error);
        }
        self.0.send(item)
    }

    fn receive(&mut self) -> impl Future<Output = Option<RxJsonRpcMessage<RoleServer>>> + Send {
        self.0.receive()
    }

    fn close(&mut self) -> impl Future<Output = Result<(), Self::Error>> + Send {
        self.0.close()
    }
}

/// `error` with each of its texts cut, its code kept: what else its data tells,
/// such as the protocol versions there are, the agent can still use. Data long
/// for another reason is left out.
fn shorten(error: &mut ErrorData) {
    error.message = log::cut(&error.message, KEPT).into();
    if let Some(data) = &mut error.data {
        cut_texts(data);
    }
    if json_bytes(&error.data) > af_agent::ANSWER_BYTES_MAX / 4 {
        error.data = None;
    }
}

fn cut_texts(value: &mut Value) {
    match value {
        Value::String(text) => *text = log::cut(text, KEPT),
        Value::Array(items) => items.iter_mut().for_each(cut_texts),
        Value::Object(object) => object.values_mut().for_each(cut_texts),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::model::ErrorCode;
    use serde_json::json;

    #[test]
    fn a_long_refusal_keeps_its_code_and_what_is_short_in_it() {
        let long = "a".repeat(2 * af_agent::ANSWER_BYTES_MAX);
        let data = json!({ "requested": long, "supported": ["2025-06-18"], "n": [{ "x": long }] });
        let mut error = ErrorData::new(ErrorCode(-32022), long.clone(), Some(data));
        shorten(&mut error);
        assert_eq!(error.code, ErrorCode(-32022));
        assert_eq!(error.message.len(), KEPT + 3);
        let data = error.data.unwrap_or_default();
        assert_eq!(data["supported"], json!(["2025-06-18"]));
        assert_eq!(data["requested"].as_str().map(str::len), Some(KEPT + 3));
        assert_eq!(data["n"][0]["x"].as_str().map(str::len), Some(KEPT + 3));

        // Long by a name, or by how much there is, not by one text.
        for data in [json!({ long.as_str(): 1 }), json!(vec!["a"; 200_000])] {
            let mut error = ErrorData::new(ErrorCode(-32602), "Refused", Some(data));
            shorten(&mut error);
            assert_eq!(error.message, "Refused");
            assert!(error.data.is_none());
        }
    }
}
