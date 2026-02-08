#[cfg(test)]
mod tests {
    use super::*;
    use decarb_core::{
        CostEstimate, EnergySource, EnergySystem, SimulationEngine, TimeHorizon,
    };
    use opentelemetry::trace::{Span, SpanContext, SpanId, TraceFlags, TraceId, TraceState};
    use opentelemetry::KeyValue;
    use std::collections::HashMap;
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::Mutex;

    // Mock tracer for testing
    #[derive(Clone)]
    struct MockTracer {
        spans: Arc<Mutex<Vec<String>>>,
    }

    impl MockTracer {
        fn new() -> (Self, Arc<Mutex<Vec<String>>>) {
            let spans = Arc::new(Mutex::new(Vec::new()));
            (
                Self {
                    spans: spans.clone(),
                },
                spans,
            )
        }
    }

    struct MockSpan {
        name: String,
        attributes: Arc<Mutex<Vec<KeyValue>>>,
        spans_log: Arc<Mutex<Vec<String>>>,
        context: SpanContext,
    }

    impl MockSpan {
        fn new(name: String, spans_log: Arc<Mutex<Vec<String>>>) -> Self {
            spans_log.lock().unwrap().push(format!("start:{}", name));
            Self {
                name,
                attributes: Arc::new(Mutex::new(Vec::new())),
                spans_log,
                context: SpanContext::new(
                    TraceId::from_bytes([0; 16]),
                    SpanId::from_bytes([0; 8]),
                    TraceFlags::default(),
                    false,
                    TraceState::default(),
                ),
            }
        }
    }

    impl Span for MockSpan {
        fn add_event_with_timestamp<T>(
            &mut self,
            _name: T,
            _timestamp: std::time::SystemTime,
            _attributes: Vec<KeyValue>,
        ) where
            T: Into<std::borrow::Cow<'static, str>>,
        {
        }

        fn span_context(&self) -> &SpanContext {
            &self.context
        }

        fn is_recording(&self) -> bool {
            true
        }

        fn set_attribute(&mut self, attribute: KeyValue) {
            self.attributes.lock().unwrap().push(attribute);
        }

        fn set_status(&mut self, _status: opentelemetry::trace::Status) {}

        fn update_name<T>(&mut self, _new_name: T)
        where
            T: Into<std::borrow::Cow<'static, str>>,
        {
        }

        fn end_with_timestamp(&mut self, _timestamp: std::time::SystemTime) {
            self.spans_log
                .lock()
                .unwrap()
                .push(format!("end:{}", self.name));
        }
    }

    impl Tracer for MockTracer {
        type Span = MockSpan;

        fn start<S>(&self, name: S) -> Self::Span
        where
            S: Into<std::borrow::Cow<'static, str>>,
        {
            MockSpan::new(name.into().to_string(), self.spans.clone())
        }

        fn span_builder<S>(&self, _name: S) -> opentelemetry::trace::SpanBuilder
        where
            S: Into<std::borrow::Cow<'static, str>>,
        {
            opentelemetry::trace::SpanBuilder::from_name("")
        }

        fn build_with_context(
            &self,
            _builder: opentelemetry::trace::SpanBuilder,
            _parent_cx: &opentelemetry::Context,
        ) -> Self::Span {
            MockSpan::new("test".to_string(), self.spans.clone())
        }
    }

    // Mock SimulationEngine for testing
    struct MockSimulationEngine {
        delay_ms: u64,
    }

    impl SimulationEngine for MockSimulationEngine {
        fn run_scenario(
            &self,
            scenario: &Scenario,
            _config: &SimulationConfig,
        ) -> Pin<Box<dyn Future<Output = EngineResult<SimulationResult>> + Send + '_>> {
            let delay = self.delay_ms;
            let scenario_id = scenario.id.clone();
            Box::pin(async move {
                // Simulate some work
                tokio::time::sleep(tokio::time::Duration::from_millis(delay)).await;
                Ok(SimulationResult {
                    total_emissions_kg_co2: 1000.0,
                    total_cost_eur: 5000.0,
                    feasible: true,
                    metadata: HashMap::from([("scenario_id".to_string(), scenario_id)]),
                })
            })
        }

        fn validate_scenario(
            &self,
            _scenario: &Scenario,
        ) -> Pin<Box<dyn Future<Output = EngineResult<()>> + Send + '_>> {
