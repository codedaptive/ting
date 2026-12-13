//! `looks_like_cuda_source`: the fork's `looksLikeCudaSource`.

/// Whether a C or C++ file without a CUDA extension carries a strong CUDA marker: the execution-space specifiers
/// only nvcc defines (`__global__`, `__device__`, `__constant__`) or the runtime's `cudaStream_t`. Weak markers
/// (`dim3`, `<<<`) are left out on purpose.
pub fn looks_like_cuda_source(units: &[u16]) -> bool {
    [&b"__global__"[..], b"__device__", b"__constant__", b"cudaStream_t"].iter().any(|marker| {
        let marker: Vec<u16> = marker.iter().map(|&b| u16::from(b)).collect();
        units.windows(marker.len()).any(|w| w == marker.as_slice())
    })
}
