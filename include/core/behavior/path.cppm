export module core_behavior:path;

import std;

export namespace core::behavior {

/** @brief Request-target helpers for PostgREST routes. */
class RestPath
{
public:
    explicit RestPath(std::string_view target) :
        m_target{target}
    {
    }

    /** @brief Full request target, query string included. */
    [[nodiscard]] std::string_view target() const noexcept
    {
        return m_target;
    }

    /** @brief Last path segment, used as the primary key on `/table/:id`. */
    [[nodiscard]] std::string id() const
    {
        const std::string path = path_only();
        const auto slash = path.rfind('/');
        return slash == std::string::npos ? path : path.substr(slash + 1);
    }

    /** @brief Parses `Range: start-end` into `{start, end}`. */
    [[nodiscard]] std::optional<std::pair<std::size_t, std::size_t>>
    range(std::string_view value) const
    {
        const auto dash = value.find('-');
        if (dash == std::string_view::npos) {
            return std::nullopt;
        }
        const auto start_text = value.substr(0, dash);
        const auto end_text = value.substr(dash + 1);
        std::size_t start{0};
        std::size_t end{0};
        const auto a =
            std::from_chars(start_text.data(), start_text.data() + start_text.size(), start);
        const auto b = std::from_chars(end_text.data(), end_text.data() + end_text.size(), end);
        if (a.ec != std::errc{} || b.ec != std::errc{} || end < start) {
            return std::nullopt;
        }
        return std::pair{start, end};
    }

    [[nodiscard]] bool prefers_representation(std::string_view prefer) const
    {
        return prefer.find("return=representation") != std::string_view::npos;
    }

    [[nodiscard]] bool prefers_count(std::string_view prefer) const
    {
        return prefer.find("count=exact") != std::string_view::npos ||
               prefer.find("count=planned") != std::string_view::npos ||
               prefer.find("count=estimated") != std::string_view::npos;
    }

    [[nodiscard]] bool wants_single_object(std::string_view accept) const
    {
        return accept.find("vnd.pgrst.object") != std::string_view::npos;
    }

private:
    [[nodiscard]] std::string path_only() const
    {
        const auto question = m_target.find('?');
        std::string path{question == std::string_view::npos ? m_target
                                                            : m_target.substr(0, question)};
        while (!path.empty() && path.back() == '/') {
            path.pop_back();
        }
        return path;
    }

    std::string m_target{};
};

} // namespace core::behavior
