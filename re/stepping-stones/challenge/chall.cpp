#include "include/mixed_array.hpp"
#include <cstdio>
#include <cstdlib>
#include <iostream>
#include <ranges>
#include <string>

using namespace std::string_view_literals;
extern "C" {
extern const char text_start[];
extern const char text_end[];
}

void unreachable();
int cc_quota = 6;

__attribute__((noinline)) void success() {
  std::cout << mixed::from_string("License Valid! Access granted.\n\x00");
}
__attribute__((noinline)) void failure() {
  std::cout << mixed::from_string("Invalid product key. Access denied.\n\x00");
}

__attribute__((noinline)) int breakpoint_countdown() {
  const char *start = text_start;
  const char *end = text_end;

#pragma GCC unroll 1
  for (const char *ptr = start; ptr < end; ++ptr) {
    cc_quota -= (static_cast<unsigned char>(*ptr) == 0xCC);
  }
  if (0 == cc_quota) {
    return 0;
  } else {
    unreachable();
  }
}

__attribute__((noinline, naked)) void unreachable() { __builtin_unreachable(); }
int main() {
  std::cout << "Enter product key: ";
  std::string input;
  std::cin >> input;

  static constexpr mixed::array<mixed::array<char, 32>, 14> expected_licenses =
      std::array{mixed::from_string("BtSCTF{XXXX-YYYY-ZZZZ-WWWW-1A2B}"),
                 mixed::from_string("BtSCTF{AAAA-BBBB-CCCC-DDDD-3F4E}"),
                 mixed::from_string("BtSCTF{DEAD-BEEF-BAB3-CAFE-2E3C}"),
                 mixed::from_string("BtSCTF{QWER-TYUI-OPAS-DFGH-9C8D}"),
                 mixed::from_string("BtSCTF{WXYZ-ABCD-1234-5678-7B6A}"),
                 mixed::from_string("BtSCTF{DEAD-BEEF-BABE-CAFE-2E3C}"),
                 mixed::from_string("BtSCTF{DEFA-ACCA-1020-0201-5F1D}"),
                 mixed::from_string("BtSCTF{0000-1111-2222-3333-4A5B}"),
                 mixed::from_string("BtSCTF{ZZZZ-YYYY-XXXX-WWWW-8C9D}"),
                 mixed::from_string("BtSCTF{HACK-THE-PLAN-ET666-0F1E}"),
                 mixed::from_string("BtSCTF{TEST-TEST-TEST-TEST-2D3F}"),
                 mixed::from_string("BtSCTF{JUST-SOME-JUNK-DATA-4B5A}"),
                 mixed::from_string("BtSCTF{1337-B33F-CAFE-CODE-6C7E}"),
                 mixed::from_string("BtSCTF{5T3P-P1NG-STON-ES00-8D9F}")};

  if (input.size() == 32) {
    std::span<char> input_span{input};

    breakpoint_countdown();
    auto last = expected_licenses.size() - 1 + cc_quota;
    for (std::size_t i = 0; i <= last; ++i) {
      if (expected_licenses[i] == input_span && i == last) {
        success();
        return EXIT_SUCCESS;
      }
    }
  }

  failure();
  return EXIT_FAILURE;
}