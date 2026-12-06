export module utils_reflect:string_literal;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace utils::reflect {

/** @brief Structural NTTP wrapper so a string literal can be a template argument. */
template<std::size_t N>
class StringLiteral
{
    public:
    char value[N]{};

    consteval StringLiteral(const char (&source)[N]) noexcept
    {
        std::copy_n(source, N, value);
    }

    [[nodiscard]] constexpr std::string_view view() const noexcept
    {
        return {value, N - 1};
    }

    [[nodiscard]] constexpr operator std::string_view() const noexcept
    {
        return view();
    }

    template<std::size_t M>
    [[nodiscard]] constexpr bool operator==(const StringLiteral<M>& other) const noexcept
    {
        if constexpr (N != M) {
            return false;
        } else {
            for (std::size_t i = 0; i < N; ++i) {
                if (value[i] != other.value[i]) {
                    return false;
                }
            }
            return true;
        }
    }
};

} // namespace utils::reflect

#ifdef CONGELADO_TEST
namespace utils::reflect::tests {
using namespace boost::ut;

suite<"utils_reflect_string_literal"> utils_reflect_string_literal_suite = []
{
    "wraps a literal and compares structurally"_test = []
    {
        constexpr StringLiteral name{"users"};
        expect(name.view() == "users");
        expect(name == StringLiteral{"users"});
        expect(!(name == StringLiteral{"user"}));
    };
};

} // namespace utils::reflect::tests
#endif
