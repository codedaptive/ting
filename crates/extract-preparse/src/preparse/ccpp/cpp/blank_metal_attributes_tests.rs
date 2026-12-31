// codechi:test zut
use super::blank_metal_attributes;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_metal_attributes(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_attribute_lists() {
    assert_eq!(run("float3 position [[attribute(0)]];"), format!("float3 position {};", " ".repeat(16)));
    assert_eq!(run("constant U &u [[buffer(0), raster_order_group(0)]]"), format!("constant U &u {}", " ".repeat(36)));
    assert_eq!(run("float4 p [[ position ]];"), format!("float4 p {};", " ".repeat(14)));
}

#[test]
fn leaves_lambda_subscripts() {
    for src in ["arr[[]{ return 0; }()]", "x[[y]z]"] {
        assert_eq!(run(src), src);
    }
}
