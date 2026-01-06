<!--toc:start-->
- [run with](#run-with)
- [outcomes](#outcomes)
- [Insights](#insights)
<!--toc:end-->

This is a benchmark for a [PR opened at tursodb](https://github.com/tursodatabase/turso/pull/4060)

## run with

```bash
cargo bench --bench params_cow

```

## outcomes

```bash
named_params_creation/String_allocation/1
                        time:   [32.562 ns 32.630 ns 32.699 ns]
Found 3 outliers among 100 measurements (3.00%)
  2 (2.00%) high mild
  1 (1.00%) high severe
named_params_creation/Cow_borrowed/1
                        time:   [8.7740 ns 8.8117 ns 8.8506 ns]
Found 4 outliers among 100 measurements (4.00%)
  1 (1.00%) low mild
  1 (1.00%) high mild
  2 (2.00%) high severe
named_params_creation/Cow_owned/1
                        time:   [33.828 ns 33.918 ns 34.006 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) high mild
named_params_creation/String_allocation/5
                        time:   [126.19 ns 126.51 ns 126.83 ns]
Found 3 outliers among 100 measurements (3.00%)
  2 (2.00%) high mild
  1 (1.00%) high severe
named_params_creation/Cow_borrowed/5
                        time:   [11.769 ns 11.811 ns 11.857 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) high mild
named_params_creation/Cow_owned/5
                        time:   [127.84 ns 128.02 ns 128.20 ns]
Found 2 outliers among 100 measurements (2.00%)
  2 (2.00%) high mild
named_params_creation/String_allocation/10
                        time:   [392.40 ns 392.62 ns 392.84 ns]
Found 2 outliers among 100 measurements (2.00%)
  2 (2.00%) high mild
named_params_creation/Cow_borrowed/10
                        time:   [16.655 ns 16.681 ns 16.708 ns]
Found 6 outliers among 100 measurements (6.00%)
  2 (2.00%) low mild
  2 (2.00%) high mild
  2 (2.00%) high severe
named_params_creation/Cow_owned/10
                        time:   [392.35 ns 392.72 ns 393.14 ns]
Found 3 outliers among 100 measurements (3.00%)
  2 (2.00%) high mild
  1 (1.00%) high severe
```

## Insights

- `Cow` scales perfectly, from `8.7 ns` to `16.6 ns` when parameters increase from 1 to 10
- String_allocation and Cow_owned perform nearly identical, so it's not a problem or a big downside using `Cow` here.
- The performance gap widens as parameter count increases (3.7x -> 23.5x difference)
