# AXPY over Poulpy

> **A FHERMA reference implementation on [Poulpy](https://github.com/poulpy-fhe/poulpy) (Apache-2.0).**
> Implements [`axpy` / `secret-vectors@1.0.0`](https://fherma.io/kernels/axpy).

a·x + y with both vectors secret and the scalar public: the scalar rides in as a plaintext vector, one rescale, one addition. Torus 109 bits at ring degree 4096, under the toolchain's 128-bit floor. The scheme is approximate; the answer is not — decoding rounds back to the exact i16.

Run: see solution/README.md.

License: Apache-2.0.
