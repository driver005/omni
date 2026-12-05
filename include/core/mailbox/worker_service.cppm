export module core_mailbox:worker_service;

import std;
import :worker;

export namespace core::mailbox {

/** @brief Pull loop for one model worker. */
class ModelWorkerService
{
public:
    ModelWorkerService(
        ModelWorkerRunner& runner,
        std::string model,
        std::string worker_id,
        std::chrono::milliseconds poll_interval = std::chrono::milliseconds{500}
    ) :
        m_runner{runner},
        m_model{std::move(model)},
        m_worker_id{std::move(worker_id)},
        m_poll_interval{poll_interval}
    {
    }

    std::size_t tick()
    {
        return m_runner.run_once(m_model, m_worker_id, 16, 30);
    }

    void run_until(const std::stop_token& stop)
    {
        while (!stop.stop_requested()) {
            (void)tick();
            std::this_thread::sleep_for(m_poll_interval);
        }
    }

private:
    ModelWorkerRunner& m_runner;
    std::string m_model;
    std::string m_worker_id;
    std::chrono::milliseconds m_poll_interval;
};

} // namespace core::mailbox
