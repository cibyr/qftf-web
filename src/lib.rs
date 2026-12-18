use anyhow::Result;
use iroh::Endpoint;
use iroh::endpoint::presets;
use tracing::level_filters::LevelFilter;
use tracing_subscriber_wasm::MakeConsoleWriter;
use wasm_bindgen::{JsError, prelude::wasm_bindgen};

#[wasm_bindgen(start)]
fn start() {
    console_error_panic_hook::set_once();

    tracing_subscriber::fmt()
        .with_max_level(LevelFilter::INFO)
        .with_writer(
            // To avoid trace events in the browser from showing their JS backtrace
            MakeConsoleWriter::default().map_trace_level_to(tracing::Level::DEBUG),
        )
        // If we don't do this in the browser, we get a runtime error.
        .without_time()
        .with_ansi(false)
        .init();

    tracing::info!("(testing logging) Logging setup");
}

#[wasm_bindgen]
pub struct QftfInitiator {
    endpoint: Endpoint,
}

#[wasm_bindgen]
impl QftfInitiator {
    pub async fn spawn() -> Result<Self, JsError> {
        let endpoint = Endpoint::builder(presets::N0)
            .bind()
            .await
            .map_err(to_js_err)?;

        Ok(Self{ endpoint })
    }

    pub fn node_addr(&self) -> String {
        format!("{:?}", self.endpoint.addr())
    }

    async fn do_qftf(&self, txcode: String, rxcode: String) -> Result<()> {
        qftf::initiate(&self.endpoint, &txcode, &rxcode).await?;

        tracing::info!("Yay!");

        Ok(())
    }

    pub async fn trigger_qftf(&self, txcode: String, rxcode: String) -> Result<(), JsError> {
        self.do_qftf(txcode, rxcode).await.map_err(to_js_err)
    }
}

fn to_js_err(err: impl Into<anyhow::Error>) -> JsError {
    let err: anyhow::Error = err.into();
    JsError::new(&err.to_string())
}
