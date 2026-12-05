# Observability

Hatboo can export OpenTelemetry traces, metrics and logs over OTLP/HTTP. The
`hatboo-cli` default build includes the `otel` feature; a build without it
simply ignores the settings below.

## Nothing is exported by default

Export only starts when you configure an exporter and endpoint. There is no
telemetry endpoint compiled in (`TELEMETRY_ENDPOINT = None`), and
`hatboo doctor --privacy` lists what a configuration can reach.

## Configuration

Standard OpenTelemetry environment variables are read:

| Variable | Purpose |
| --- | --- |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | Collector base URL, e.g. `http://localhost:4318`. |
| `OTEL_EXPORTER_OTLP_PROTOCOL` | `http/protobuf` (gRPC is not built in and is refused with a warning). |
| `OTEL_EXPORTER_OTLP_TIMEOUT` | Export timeout in milliseconds. |
| `OTEL_TRACES_EXPORTER`, `OTEL_METRICS_EXPORTER`, `OTEL_LOGS_EXPORTER` | `otlp`, `none` or `stdout` per signal. |
| `OTEL_SERVICE_NAME` | Overrides the default `service.name` (`hatboo`). |
| `OTEL_RESOURCE_ATTRIBUTES` | Extra resource attributes (`key=value,key=value`). |
| `OTEL_LOG_LEVEL` / `RUST_LOG` | Log filtering (`RUST_LOG=hatboo=debug`). |

The endpoint and timeout can also live in `config.yaml` as
`otel_exporter_otlp_endpoint` and `otel_exporter_otlp_timeout`; the
environment wins when both are set.

## Example: local collector

```powershell
# Run an OTLP/HTTP collector (for example an otel-collector or Jaeger) on :4318
$env:OTEL_EXPORTER_OTLP_ENDPOINT = "http://localhost:4318"
$env:OTEL_EXPORTER_OTLP_PROTOCOL = "http/protobuf"
$env:OTEL_TRACES_EXPORTER = "otlp"
$env:OTEL_METRICS_EXPORTER = "otlp"
$env:OTEL_LOGS_EXPORTER = "otlp"
hatboo run "explain the build script"
```

Exports are flushed when the command finishes. Any OTLP-compatible backend
(Langfuse, Laminar, MLflow, Grafana, ...) works by pointing the endpoint at it.

## What is recorded

Spans for sessions and model calls follow the OpenTelemetry GenAI semantic
conventions (`gen_ai.*` attributes), plus Hatboo metrics such as
`goose.session_starts` counters. Sensitive message content is filtered from the
log bridge.
