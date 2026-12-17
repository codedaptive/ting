// codechi:test zut
use super::looks_like_cuda_source;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn strong_markers_only() {
    for src in ["__global__ void k();", "__device__ int x;", "__constant__ float c;", "cudaStream_t s;"] {
        assert!(looks_like_cuda_source(&units(src)), "{src}");
    }
    for src in ["dim3 grid;", "a <<< b", "__host__ int f();", ""] {
        assert!(!looks_like_cuda_source(&units(src)), "{src}");
    }
}
