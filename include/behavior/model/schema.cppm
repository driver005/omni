export module behavior:schema;

import std;
import core_database;

export namespace behavior {

/** @brief Schema descriptor and migration for a behavior model. */
template<class T>
class ResourceSchema
{
public:
    [[nodiscard]] static std::string table()
    {
        return std::string{core::db::reflect::EntityMeta<T>::table};
    }

    [[nodiscard]] static std::string create_table()
    {
        return core::db::reflect::SqlGenerator{}.create_table<T>();
    }

    [[nodiscard]] static std::string drop_table()
    {
        return "DROP TABLE " + table();
    }

    [[nodiscard]] static core::db::Migration migration(std::uint64_t version = 1)
    {
        return core::db::Migration{
            version,
            table(),
            create_table(),
            drop_table(),
        };
    }
};

} // namespace behavior
