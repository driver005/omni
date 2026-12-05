export module core_behavior:outbox_emitter;

import std;
import core_database;
import core_outbox;
import :model;

export namespace core::behavior {

/** @brief Writes one durable event row for a CRUD change. No-op when no store is configured. */
template<class T>
class OutboxEmitter
{
public:
    OutboxEmitter(core::outbox::OutboxStore* store, const RestModel<T>& model) :
        m_store{store},
        m_model{&model}
    {
    }

    void emit(std::string_view operation, const T& row) const
    {
        if (m_store == nullptr) {
            return;
        }
        const std::string id = m_model->pk_string(row);
        m_store->append(
            core::outbox::Event{
                .type = std::format(
                    "{}.{}",
                    core::db::reflect::EntityMeta<T>::table,
                    operation
                ),
                .payload = std::format(R"({{"id":"{}"}})", id),
                .aggregate_id = id,
            }
        );
    }

private:
    core::outbox::OutboxStore* m_store{nullptr};
    const RestModel<T>* m_model{nullptr};
};

} // namespace core::behavior
