import std;
import interfaces;
import plugin_client_callbacks;
import test_backends;

int main()
{
    test::backends::InMemoryQueueCache cache;
    plugin::ClientCallbackStore callbacks{cache};

    if (!callbacks.register_callback("client-1", "https://example.test/hook", "secret", 60)) {
        return 1;
    }
    const auto callback = callbacks.find("client-1");
    if (!callback || callback->url != "https://example.test/hook" ||
        callback->secret != "secret") {
        return 2;
    }
    callbacks.revoke("client-1");
    if (callbacks.find("client-1").has_value()) {
        return 3;
    }

    std::string job_id;
    cache.enqueue(
        "jobs",
        R"({"input":42})",
        [&job_id](std::string_view value)
        {
            job_id = std::string{value};
        }
    );
    if (job_id.empty()) {
        return 4;
    }

    std::vector<interfaces::QueueLease> leases;
    cache.claim(
        "jobs",
        "worker-1",
        1,
        30'000,
        [&leases](std::vector<interfaces::QueueLease> claimed)
        {
            leases = std::move(claimed);
        }
    );
    if (leases.size() != 1 || leases.front().id != job_id) {
        return 5;
    }

    bool acked = false;
    cache.ack(
        "jobs",
        leases.front().id,
        leases.front().token,
        [&acked](std::string_view value)
        {
            acked = !value.empty();
        }
    );
    return acked ? 0 : 6;
}
