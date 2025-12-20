Linux required. 

It will create two graphs comparing the missed branches, with and without the BPU trasher interleaved:
```
cargo run --release
open results_sizes_bpu_trasher.svg
open results_sizes.svg
```

Based on https://lemire.me/blog/2019/10/16/benchmarking-is-hard-processors-learn-to-predict-branches/


