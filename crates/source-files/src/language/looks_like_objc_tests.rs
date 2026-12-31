// codechi:test zut
use super::looks_like_objc::looks_like_objc;

#[test]
fn sees_objc_directives_in_the_sample() {
    assert!(looks_like_objc("@interface Foo : NSObject\n@end\n"));
    assert!(looks_like_objc("@protocol P\n@end\n"));
    assert!(looks_like_objc("@implementation Foo\n@synthesize bar;\n@end\n"));
    assert!(!looks_like_objc("#ifndef STDIO_H\nvoid printf();\n#endif\n"));
    assert!(!looks_like_objc("// see @interfaces in the docs\n"));
    let late = format!("{}@interface Foo\n", "/* pad */\n".repeat(1000));
    assert!(!looks_like_objc(&late));
}
