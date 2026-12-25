# Methods: batch

## batch_kernel

Names the kernel that the batch functions run.

It is a definition. The code returns `"neon"` when the feature `simd` is on, the target is aarch64 and the
processor check passes; `"avx2"` when the feature is on and the check passes on another target; else `"scalar"`.
No equation and no error: it returns a fixed string.
