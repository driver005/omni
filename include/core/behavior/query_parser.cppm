export module core_behavior:query_parser;

import std;
import core_database;
import :rest_types;

export namespace core::behavior {

/** @brief Parses a PostgREST query string into RestQuery. */
class RestQueryParser
{
public:
    [[nodiscard]] std::expected<RestQuery, std::string> parse(std::string_view target) const
    {
        RestQuery query;
        const auto question = target.find('?');
        if (question == std::string_view::npos || question + 1 >= target.size()) {
            return query;
        }
        for (const auto part: split_top(target.substr(question + 1), '&')) {
            if (part.empty()) {
                continue;
            }
            const auto equals = part.find('=');
            if (equals == std::string_view::npos) {
                return std::unexpected{std::string{"query parameter is missing '='"}};
            }
            const std::string key = url_decode(part.substr(0, equals));
            const std::string value = url_decode(part.substr(equals + 1));

            if (key == "select") {
                query.select.clear();
                for (const auto column: split_top(value, ',')) {
                    const std::string name{trim(column)};
                    if (name.empty() || name == "*") {
                        query.select.clear();
                        break;
                    }
                    query.select.push_back(name);
                }
            } else if (key == "order") {
                query.order.clear();
                for (const auto item: split_top(value, ',')) {
                    auto status = parse_order(trim(item), query.order);
                    if (!status) {
                        return std::unexpected{status.error()};
                    }
                }
            } else if (key == "limit") {
                auto parsed = parse_size(value);
                if (!parsed) {
                    return std::unexpected{std::string{"invalid limit"}};
                }
                query.limit = *parsed;
            } else if (key == "cursor") {
                query.cursor = value;
            } else if (key == "offset") {
                auto parsed = parse_size(value);
                if (!parsed) {
                    return std::unexpected{std::string{"invalid offset"}};
                }
                query.offset = *parsed;
            } else if (key == "and") {
                auto group = parse_group(value);
                if (!group) {
                    return std::unexpected{group.error()};
                }
                query.filters.insert(
                    query.filters.end(),
                    std::make_move_iterator(group->begin()),
                    std::make_move_iterator(group->end())
                );
            } else if (key == "or") {
                auto group = parse_group(value);
                if (!group) {
                    return std::unexpected{group.error()};
                }
                query.or_groups.push_back(std::move(*group));
            } else if (key == "on_conflict") {
                // Recognized by PostgREST, not implemented here.
            } else {
                auto filter = parse_filter(key + "." + value);
                if (!filter) {
                    return std::unexpected{
                        std::string{"invalid filter for parameter '"} + key + "'"
                    };
                }
                query.filters.push_back(std::move(*filter));
            }
        }
        return query;
    }

private:
    [[nodiscard]] std::string_view trim(std::string_view text) const
    {
        const auto begin = text.find_first_not_of(" \t\r\n");
        if (begin == std::string_view::npos) {
            return {};
        }
        const auto end = text.find_last_not_of(" \t\r\n");
        return text.substr(begin, end - begin + 1);
    }

    [[nodiscard]] std::string lower(std::string_view text) const
    {
        std::string out{text};
        std::ranges::transform(
            out,
            out.begin(),
            [](unsigned char c)
            {
                return static_cast<char>(std::tolower(c));
            }
        );
        return out;
    }

    [[nodiscard]] std::string url_decode(std::string_view text) const
    {
        std::string out;
        out.reserve(text.size());
        for (std::size_t i = 0; i < text.size(); ++i) {
            const char c = text[i];
            if (c == '+') {
                out.push_back(' ');
                continue;
            }
            if (c == '%' && i + 2 < text.size()) {
                const int hi = hex(text[i + 1]);
                const int lo = hex(text[i + 2]);
                if (hi >= 0 && lo >= 0) {
                    out.push_back(static_cast<char>((hi << 4) | lo));
                    i += 2;
                    continue;
                }
            }
            out.push_back(c);
        }
        return out;
    }

    [[nodiscard]] int hex(char value) const
    {
        if (value >= '0' && value <= '9') {
            return value - '0';
        }
        if (value >= 'a' && value <= 'f') {
            return value - 'a' + 10;
        }
        if (value >= 'A' && value <= 'F') {
            return value - 'A' + 10;
        }
        return -1;
    }

    [[nodiscard]] std::vector<std::string_view>
    split_top(std::string_view text, char separator) const
    {
        std::vector<std::string_view> parts;
        std::size_t depth = 0;
        std::size_t start = 0;
        for (std::size_t i = 0; i < text.size(); ++i) {
            if (text[i] == '(') {
                ++depth;
            } else if (text[i] == ')' && depth > 0) {
                --depth;
            } else if (text[i] == separator && depth == 0) {
                parts.push_back(text.substr(start, i - start));
                start = i + 1;
            }
        }
        parts.push_back(text.substr(start));
        return parts;
    }

    [[nodiscard]] std::optional<std::size_t> parse_size(std::string_view text) const
    {
        const auto value = trim(text);
        if (value.empty()) {
            return std::nullopt;
        }
        std::size_t parsed{0};
        const auto result = std::from_chars(value.data(), value.data() + value.size(), parsed);
        if (result.ec != std::errc{} || result.ptr != value.data() + value.size()) {
            return std::nullopt;
        }
        return parsed;
    }

    [[nodiscard]] std::expected<void, std::string>
    parse_order(std::string_view item, std::vector<RestOrder>& out) const
    {
        const auto pieces = split_top(item, '.');
        if (pieces.empty() || pieces[0].empty()) {
            return std::unexpected{std::string{"invalid order clause"}};
        }
        std::string direction{"asc"};
        if (pieces.size() >= 2) {
            direction = lower(pieces[1]);
        }
        if (direction != "asc" && direction != "desc") {
            return std::unexpected{std::string{"invalid order direction"}};
        }
        out.push_back(
            RestOrder{
                .column = std::string{pieces[0]},
                .direction = direction == "desc" ? core::db::SortOrder::DESC
                                                 : core::db::SortOrder::ASC,
            }
        );
        return {};
    }

    [[nodiscard]] std::optional<RestFilter> parse_filter(std::string_view element) const
    {
        element = trim(element);
        const auto first = element.find('.');
        if (first == std::string_view::npos || first == 0) {
            return std::nullopt;
        }
        RestFilter filter;
        filter.column = std::string{element.substr(0, first)};
        auto tail = element.substr(first + 1);
        const auto second = tail.find('.');
        if (second == std::string_view::npos) {
            return std::nullopt;
        }
        filter.op = std::string{tail.substr(0, second)};
        filter.value = std::string{tail.substr(second + 1)};
        if (filter.op.empty()) {
            return std::nullopt;
        }
        return filter;
    }

    [[nodiscard]] std::expected<std::vector<RestFilter>, std::string>
    parse_group(std::string_view value) const
    {
        value = trim(value);
        if (value.size() < 2 || value.front() != '(' || value.back() != ')') {
            return std::unexpected{std::string{"filter group must be wrapped in parentheses"}};
        }
        const auto inner = value.substr(1, value.size() - 2);
        std::vector<RestFilter> filters;
        for (const auto part: split_top(inner, ',')) {
            auto filter = parse_filter(part);
            if (!filter) {
                return std::unexpected{std::string{"invalid filter element in group"}};
            }
            filters.push_back(std::move(*filter));
        }
        if (filters.empty()) {
            return std::unexpected{std::string{"empty filter group"}};
        }
        return filters;
    }
};

} // namespace core::behavior
