# Branch Prediction Unit (BPU) Trasher Showcase

This is a small showcase of the BPU Trasher in action.
It will create two graphs comparing the missed branches ratio, with and without the BPU trasher interleaved:
```
cargo run --release
open results_sizes_bpu_trasher.svg results_sizes.svg
```

Linux required. 

Based on https://lemire.me/blog/2019/10/16/benchmarking-is-hard-processors-learn-to-predict-branches/


