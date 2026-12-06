import std;

import interfaces;
import shared;
import core_client;
import core_contract;
import core_events;
import core_logger;
import core_otel;
import core_serde;
import io_base_engine;
import io_base_leverage;
import io_layer_http2;
import io_buffering;

namespace {

void sleep_ms(std::chrono::milliseconds millis)
{
    std::this_thread::sleep_for(millis);
}

} // namespace

int main(int argc, char** argv)
{
    const std::string HOST = argc > 1 ? argv[1] : "127.0.0.1";
    const std::uint16_t PORT =
        argc > 2 ? static_cast<std::uint16_t>(std::stoi(argv[2])) : std::uint16_t{18'080};
    const std::string PATH = argc > 3 ? argv[3] : "/health";
    // Optional 4th arg turns the request into a POST carrying that body — exercises the
    // body-carrying request path (HEADERS without END_STREAM + DATA with END_STREAM).
    const std::optional<std::string> BODY =
        argc > 4 ? std::optional<std::string>{argv[4]} : std::nullopt;

    // Core contexts first — without an active logger every message falls back to the raw
    // `[pre-logger]` stderr path.
    core::logger::LoggerRegistry logger_registry;
    core::events::EventBusRegistry event_bus_registry;
    serde::SerdeFormatRegistry serde_registry;
    core::otel::TracerRegistry tracer_registry;
    core::otel::MeterRegistry meter_registry;
    core::otel::LogRecordRegistry log_record_registry;

    core::logger::LoggerRegistry::set_active(&logger_registry);
    core::events::EventBusRegistry::set_active(&event_bus_registry);
    serde::SerdeFormatRegistry::set_active(&serde_registry);
    core::otel::TracerRegistry::set_active(&tracer_registry);
    core::otel::MeterRegistry::set_active(&meter_registry);
    core::otel::LogRecordRegistry::set_active(&log_record_registry);

    core::contract::ContractGroup<> group;
    core::contract::ContractThreadPool<> pool{group, 4};
    io::base::leverage::Leverager<io::base::leverage::Context> leverager;

    core::client::Register registery;
    io::layer::http2::Client client{registery.make_dispatch()};

    // `verify_peer` off: the example server mints a self-signed cert.
    io::base::flow::sync::ClientFlowSocket<
        core::contract::ContractGroup<>,
        io::base::socket::Protocol::TLS>
        flow{
            io::base::socket::Endpoint{HOST, PORT},
            leverager,
            group,
            false
        };

    std::atomic<bool> connected{false};
    flow.add_on_accept(
        [&client, &connected](
            shared::SendCallback send,
            shared::CloseCallback close
        ) -> shared::ReadCallback
        {
            auto read = client.on_connect(std::move(send), std::move(close));
            connected.store(true, std::memory_order_release);
            return read;
        }
    );

    if (auto built = flow.build(); !built) {
        std::println(std::cerr, "client: {}", built.error());
        return 1;
    }
    registery.set_runtime(client);

    // The connect + TLS handshake run through the contract pool — wait for the accept callback.
    for (auto waited = std::chrono::milliseconds{0};
         !connected.load(std::memory_order_acquire) && waited < std::chrono::seconds{5};
         waited += std::chrono::milliseconds{10}) {
        sleep_ms(std::chrono::milliseconds{10});
    }
    if (!connected.load(std::memory_order_acquire)) {
        std::println(std::cerr, "client: connect to {}:{} timed out", HOST, PORT);
        return 1;
    }

    const std::string AUTHORITY = std::format("{}:{}", HOST, PORT);
    auto request =
        (BODY ? core::client::Client::post(PATH) : core::client::Client::get(PATH))
            .build(client);
    if (BODY) {
        request->get_body().push_back(
            new io::buffering::BufferNode{std::vector<std::byte>{
                reinterpret_cast<const std::byte*>(BODY->data()),
                reinterpret_cast<const std::byte*>(BODY->data()) + BODY->size(),
            }},
            0,
            BODY->size()
        );
    }
    request->set_header(interfaces::io::types::Token::SCHEME, "https");
    request->set_header(interfaces::io::types::Token::AUTHORITY, AUTHORITY);
    request->set_header("user-agent", "congelado-example-client");

    std::atomic<bool> done{false};
    int status = 0;
    std::string body;
    registery.send(
        std::move(request),
        [&done, &status, &body](interfaces::io::IResponse& response)
        {
            status = interfaces::io::types::status_code(response.get_status());
            for (const std::byte byte: response.get_body()) {
                body.push_back(static_cast<char>(byte));
            }
            done.store(true, std::memory_order_release);
        }
    );

    for (auto waited = std::chrono::milliseconds{0};
         !done.load(std::memory_order_acquire) && waited < std::chrono::seconds{5};
         waited += std::chrono::milliseconds{10}) {
        sleep_ms(std::chrono::milliseconds{10});
    }
    if (!done.load(std::memory_order_acquire)) {
        std::println(std::cerr, "client: GET {} timed out", PATH);
        return 1;
    }

    std::println("HTTP {}", status);
    std::println("{}", body);
    return status == 200 ? 0 : 1;
}
