use extract_preparse_common::shared::blank_cuda_constructs;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_cuda_constructs(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn sp(n: usize) -> String {
    " ".repeat(n)
}

#[test]
fn blanks_specifiers_launch_bounds_and_launch_configs() {
    // The fork's kernel-ccpp-parity CUDA source.
    let src = "__global__ void step_kernel(float *data) { data[0] += 1.0f; }\n\
               void launch(float *data) { step_kernel<<<1, 256>>>(data); }\n";
    let want = format!(
        "{}void step_kernel(float *data) {{ data[0] += 1.0f; }}\nvoid launch(float *data) {{ step_kernel{}(data); }}\n",
        sp(11),
        sp(12)
    );
    assert_eq!(run(src), want);
    assert_eq!(run("__device__ __launch_bounds__(256, 2) void k();"), format!("{}void k();", sp(37)));
    assert_eq!(run("k<<<dim3{1,1},\n 4>>>(x);"), format!("k{}\n{}(x);", sp(13), sp(5)));
}

#[test]
fn leaves_unbalanced_long_or_statement_crossing_chevrons_and_longer_words() {
    for src in ["<<<<<<< HEAD {\n>>>>>>> b", "a <<< b; c >>> d", "x__global__ y", "__global__x"] {
        assert_eq!(run(src), src);
    }
    let long = format!("k<<<{}>>>()", "a".repeat(401));
    assert_eq!(run(&long), long);
}
