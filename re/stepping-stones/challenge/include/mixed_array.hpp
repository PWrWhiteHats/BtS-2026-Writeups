#pragma once
#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdlib>
#include <iterator>
#include <numeric>
#include <ostream>
#include <span>
#include <stdexcept>
#include <string_view>
#include <type_traits>
#include <utility>

#if __cplusplus < 202002L
#error "use (at least) C++20"
#endif

namespace mixed {

template <typename T, std::size_t N> class array;

template <typename T, std::size_t N> class iter {
public:
  using iterator_category = std::random_access_iterator_tag;
  using difference_type = std::ptrdiff_t;
  using value_type = std::remove_const_t<T>;
  using pointer = T *;
  using reference = T &;
  using size_type = std::size_t;

private:
  using container_type =
      std::conditional_t<std::is_const_v<T>, const array<value_type, N>,
                         array<value_type, N>>;

  container_type *data;
  size_type idx;

public:
  constexpr iter(container_type &c, size_type idx_ = 0) noexcept
      : data(&c), idx(idx_) {}
  constexpr iter(const iter &it) noexcept = default;
  constexpr iter &operator=(const iter &) noexcept = default;

  constexpr reference operator*() const noexcept { return (*data)[idx]; }

  constexpr pointer operator->() const noexcept { return &((*data)[idx]); }

  constexpr iter &operator++() noexcept {
    ++idx;
    return *this;
  }

  constexpr iter operator++(int) noexcept {
    auto tmp = *this;
    ++*this;
    return tmp;
  }

  constexpr iter &operator--() noexcept {
    --idx;
    return *this;
  }

  constexpr iter operator--(int) noexcept {
    auto tmp = *this;
    --*this;
    return tmp;
  }
  constexpr iter &operator+=(difference_type n) noexcept {
    idx += n;
    return *this;
  }

  constexpr iter &operator-=(difference_type n) noexcept {
    idx -= n;
    return *this;
  }

  constexpr iter operator+(difference_type n) const noexcept {
    return iter{*data, idx + n};
  }

  constexpr iter operator-(difference_type n) const noexcept {
    return iter{*data, idx - n};
  }
  constexpr difference_type operator-(const iter &other) const noexcept {
    return idx - other.idx;
  }

  constexpr bool operator==(const iter &another) const noexcept {
    return (idx == another.idx) and (data == another.data);
  }

  constexpr bool operator!=(const iter &another) const noexcept {
    return !(*this == another);
  }
};

template <typename T, std::size_t N> class array {
public:
  using value_type = T;
  using reference = T &;
  using const_reference = const T &;
  using difference_type = std::ptrdiff_t;
  using size_type = std::size_t;
  using pointer = T *;
  using const_pointer = const T *;
  using iterator = iter<value_type, N>;
  using const_iterator = iter<const value_type, N>;

private:
  size_type mix_constant = 2137 + N * 1337;
  T storage[N];

  constexpr size_type mix(size_type idx) const noexcept {
    [[assume(mix_constant != 1)]];
    return (idx * mix_constant) % N;
  }
  template <typename ElementType>
  static constexpr size_type compute_sum(const ElementType& e) {
    if constexpr (std::is_arithmetic_v<ElementType>) {
      return static_cast<size_type>(e);
    } else if constexpr (requires { e.begin(); e.end(); }) {
      size_type s = 0;
      for (const auto& val : e) {
        s += compute_sum(val);
      }
      return s;
    } else {
      return 0;
    }
  }

  constexpr size_type compute_mix_constant(size_type sum) const noexcept {
    if (sum <= 1) sum = 2;
    while (std::gcd(sum, N) != 1 || sum == 1) { sum++; }
    return sum;
  }

public:
  constexpr array() noexcept = default;

  template <typename U> constexpr array(const std::array<U, N> &init) noexcept {
    static_assert(N > 2, "It's pointless for small containers");
    size_type sum = 0;
    for (size_type i = 0; i < N; ++i) { sum += compute_sum(init[i]); }
    mix_constant = compute_mix_constant(sum);

    for (size_type i = 0; i < N; ++i) {
      (*this)[i] = init[i];
    }
  }
  constexpr array(std::initializer_list<T> init) {
    size_type sum = 0;
    for (const auto &v : init) { sum += compute_sum(v); }
    mix_constant = compute_mix_constant(sum);

    size_type i = 0;
    for (const auto &v : init) {
      if (i >= N)
        break;
      (*this)[i++] = v;
    }
  }
  constexpr array(const std::string_view init) noexcept
    requires std::is_same_v<T, std::string_view::value_type>
      : array([init] {
          std::array<T, N> tmp{};
          for (size_type i = 0; i < N; ++i) {
            tmp[i] = (i < init.size()) ? static_cast<T>(init[i]) : T{};
          }
          return tmp;
        }()) {}

  constexpr reference operator[](size_type pos) noexcept {
    return storage[mix(pos)];
  }

  constexpr const_reference operator[](size_type pos) const noexcept {
    return storage[mix(pos)];
  }

  constexpr reference at(size_type pos) {
    if (pos >= N)
      throw std::out_of_range("mixed::array::at");
    return (*this)[pos];
  }

  constexpr const_reference at(size_type pos) const {
    if (pos >= N)
      throw std::out_of_range("mixed::array::at");
    return (*this)[pos];
  }

  constexpr iterator begin() noexcept { return iterator{*(this)}; }

  constexpr iterator end() noexcept { return iterator{*(this), size()}; }

  constexpr const_iterator begin() const noexcept {
    return const_iterator{*this};
  }

  constexpr const_iterator end() const noexcept {
    return const_iterator{*this, size()};
  }

  constexpr const_iterator cbegin() const noexcept { return begin(); }

  constexpr const_iterator cend() const noexcept { return end(); }

  constexpr size_type size() const noexcept { return N; }

  constexpr pointer raw_begin() noexcept { return &storage[0]; }
  constexpr pointer raw_end() noexcept { return &storage[size()]; }

  friend std::ostream &operator<<(std::ostream &os, const array &arr) {
    for (size_type i = 0; i < N; ++i) {
      os << arr[i];
    }
    return os;
  }
};

template <std::size_t N>
constexpr array<char, N - 1> from_string(const char (&init)[N]) noexcept {
  static_assert(N > 2, "It's pointless for small containers");
  return array<char, N - 1>(std::string_view(init, N - 1));
}

template <typename T, std::size_t N>
constexpr bool operator==(const mixed::array<T, N> &lhs,
                          mixed::array<T, N> rhs) {
  const auto shorter_size = std::min(std::size(lhs), std::size(rhs));
  const auto longer_size = std::max(std::size(lhs), std::size(rhs));
  auto l_ptr = lhs.raw_begin();
  auto r_ptr = rhs.raw_begin();

  bool equal = true;
  std::size_t i = 0;
  for (; i < shorter_size; ++i) {
    equal &= (l_ptr[i] == r_ptr[i]);
  }

  bool reached_end = (i == longer_size);
  return equal bitand reached_end;
}

template <typename T, std::size_t N>
constexpr bool operator==(const mixed::array<T, N> &lhs,
                          const std::span<T> rhs) {
  const auto shorter_size = std::min(std::size(lhs), std::size(rhs));
  const auto longer_size = std::max(std::size(lhs), std::size(rhs));
  bool equal = true;
  std::size_t i = 0;

  for (; i < shorter_size; ++i) {
    equal &= (lhs[i] == rhs[i]);
  }

  bool reached_end = (i == longer_size);
  return equal bitand reached_end;
}

template <typename T, std::size_t N>
constexpr bool operator==(const std::span<T> lhs,
                          const mixed::array<T, N> &rhs) {
  const auto shorter_size = std::min(std::size(lhs), std::size(rhs));
  const auto longer_size = std::max(std::size(lhs), std::size(rhs));
  bool equal = true;
  std::size_t i = 0;

  for (; i < shorter_size; ++i) {
    equal &= (lhs[i] == rhs[i]);
  }

  bool reached_end = (i == longer_size);
  return equal bitand reached_end;
}

} // namespace mixed
