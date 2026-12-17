//! Receiver confidence cases through the persisted resolve graph.

use super::{check, store_found, Row};

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_confidence_receivers", || {
        let rows: &[Row] = &[
            Row {
                method: "QN", case: "class receiver's own method", value: 0.85, by: "qualified-name",
                fork: "NM:25161", rust: "r/name_match/method_call/class_receiver_strategy.rs:69",
                files: &[("src/Thing.cs", "namespace App {\n public class Thing {\n  public static void Run() {}\n }\n}\n"), ("src/Use.cs", "namespace App {\n public class Use {\n  public void Go() {\n   Thing.Run();\n  }\n }\n}\n")],
                from: "src/Use.cs", target: "App::Thing::Run", imports: false,
            },
            Row {
                method: "QN", case: "class receiver inherited method", value: 0.8, by: "qualified-name",
                fork: "NM:25172", rust: "r/name_match/method_call/class_receiver_strategy.rs:87",
                files: &[("src/Base.cs", "namespace App {\n public class Base {\n  public static void Run() {}\n }\n}\n"), ("test/Child.cs", "namespace App {\n public class Child : Base {}\n}\n"), ("src/Use.cs", "namespace App {\n public class Use {\n  public void Go() {\n   Child.Run();\n  }\n }\n}\n")],
                from: "src/Use.cs", target: "App::Base::Run", imports: false,
            },
            Row {
                method: "IM", case: "capitalized receiver guess", value: 0.8, by: "instance-method",
                fork: "NM:25285", rust: "r/name_match/method_call/capitalized_receiver_strategy.rs:62",
                files: &[("lib/request.rb", "class Request\n  def raw_body\n  end\nend\n"), ("lib/use.rb", "class Use\n  def run\n    request.raw_body\n  end\nend\n")],
                from: "lib/use.rb", target: "Request::raw_body", imports: false,
            },
            Row {
                method: "IM", case: "one method-name candidate", value: 0.7, by: "instance-method",
                fork: "NM:25441", rust: "r/name_match/method_call/method_name_strategy.rs:64",
                files: &[("src/Extension.cs", "namespace App\n{\n public static class Extension\n {\n  public static string Trim2(this string s) { return s; }\n }\n}\n"), ("src/Use.cs", "namespace App\n{\n public class Use\n {\n  public void Run()\n  {\n   string s = \"a\";\n   s.Trim2();\n  }\n }\n}\n")],
                from: "src/Use.cs", target: "App::Extension::Trim2", imports: false,
            },
            Row {
                method: "QN", case: "bare class method receiver", value: 0.85, by: "qualified-name",
                fork: "NM:25161", rust: "r/name_match/match_class_method.rs:58",
                files: &[("src/a.js", "class Thing {\n  static run() {}\n}\nfunction go() {\n  Thing.run();\n}\n")],
                from: "src/a.js", target: "Thing::run", imports: false,
            },
            Row {
                method: "IM", case: "ES5 prototype method", value: 0.8, by: "instance-method",
                fork: "NM:31220", rust: "r/name_match/method_call/es5_prototype_method.rs:51",
                files: &[("src/params.js", "function Params() {}\nParams.prototype.render = render; function render() {}\n"), ("src/app.js", "export function run() {\n    new Params().render();\n}\n")],
                from: "src/app.js", target: "render", imports: true,
            },
            Row {
                method: "IM", case: "new receiver", value: 0.9, by: "instance-method",
                fork: "NM:31209", rust: "r/name_match/method_call/match_new_receiver_call.rs:36",
                files: &[("src/foo.js", "export class Foo {\n    bar() {}\n}\n"), ("src/app.js", "import { Foo } from './foo';\nexport function run() {\n    new Foo().bar();\n}\n")],
                from: "src/app.js", target: "Foo::bar", imports: true,
            },
            Row {
                method: "IM", case: "declared field receiver", value: 0.9, by: "instance-method",
                fork: "NM:25066", rust: "r/name_match/method_call/typed_receiver_call.rs:137",
                files: &[("src/ToastService.cs", "namespace Blazored.Toast\n{\n    public class ToastService\n    {\n        public void ShowInfo(string message)\n        {\n        }\n    }\n}\n"), ("test/ToastServiceTests.cs", "namespace Blazored.Toast.Tests\n{\n    public class ToastServiceTests\n    {\n        private readonly ToastService _sut;\n\n        public void ShowsInfo()\n        {\n            _sut.ShowInfo(\"m\");\n        }\n    }\n}\n")],
                from: "test/ToastServiceTests.cs", target: "Blazored.Toast::ToastService::ShowInfo", imports: false,
            },
            Row {
                method: "IM", case: "C# using alias receiver", value: 0.9, by: "instance-method",
                fork: "NM:25208", rust: "r/name_match/csharp_receiver/csharp_receiver_guesses.rs:48",
                files: &[("src/Type.cs", "namespace Some\n{\n public class Type\n {\n  public static void Run() {}\n }\n}\n"), ("src/Use.cs", "using A = Some.Type;\nnamespace App\n{\n public class Use\n {\n  public void Go()\n  {\n   A.Run();\n  }\n }\n}\n")],
                from: "src/Use.cs", target: "Some::Type::Run", imports: false,
            },
            Row {
                method: "IM", case: "Python method on own class", value: 0.85, by: "instance-method",
                fork: "NM:28511", rust: "r/python/attr_call/python_method_on_class.rs:22",
                files: &[("classes.py", "class Handler:\n    def execute(self):\n        pass\n"), ("use.py", "from classes import Handler\n\ndef invoke():\n    Handler().execute()\n")],
                from: "use.py", target: "Handler::execute", imports: false,
            },
            Row {
                method: "IM", case: "Python inherited class method", value: 0.8, by: "instance-method",
                fork: "NM:28511", rust: "r/python/attr_call/python_method_on_class.rs:22",
                files: &[("classes.py", "class Base:\n    def run(self):\n        pass\n\nclass Child(Base):\n    pass\n"), ("use.py", "from classes import Child\n\ndef invoke():\n    Child().run()\n")],
                from: "use.py", target: "Base::run", imports: false,
            },
            Row {
                method: "IM", case: "JavaScript super call", value: 0.9, by: "instance-method",
                fork: "js-super-calls.ts:59", rust: "r/js/super_calls/match_js_super_call.rs:32",
                files: &[("src/a.js", "class Base {\n  run() {}\n}\nclass Child extends Base {\n  run() {\n    super.run();\n  }\n}\n")],
                from: "src/a.js", target: "Base::run", imports: false,
            },
            Row {
                method: "QN", case: "C++ declared type lookup", value: 0.9, by: "qualified-name",
                fork: "cpp-supertypes.ts:185", rust: "r/cpp/match_cpp_declared_type.rs:55",
                files: &[("doctest.hpp", "namespace doctest {\nclass String {};\nstruct Context {\n    String s;\n};\n}\n")],
                from: "doctest.hpp", target: "doctest::String", imports: false,
            },
            Row {
                method: "QN", case: "PHP facade forwards class receiver", value: 0.85, by: "qualified-name",
                fork: "NM:25166", rust: "r/name_match/method_call/class_receiver_strategy.rs:69",
                files: &[("src/Pay.php", "<?php\nnamespace App\\Facades;\nuse Illuminate\\Support\\Facades\\Facade;\nuse App\\Services\\Payments;\nclass Pay extends Facade {\n    protected static function getFacadeAccessor() {\n        return Payments::class;\n    }\n}\n"), ("src/Payments.php", "<?php\nnamespace App\\Services;\nclass Payments {\n    function charge() {}\n}\n"), ("src/Use.php", "<?php\nnamespace App\\Client;\nuse App\\Facades\\Pay;\nclass Client {\n    function run() {\n        Pay::charge();\n    }\n}\n")],
                from: "src/Use.php", target: "App\\Services::Payments::charge", imports: false,
            },
            Row {
                method: "QN", case: "Dart static chain link", value: 0.85, by: "qualified-name",
                fork: "NM:5402", rust: "r/name_match/dart_scope/chain_type/match_dart_chain_link.rs:15,49",
                files: &[("lib/foo.dart", "class Foo {\n  static void run() {}\n}\n"), ("lib/use.dart", "import 'foo.dart';\nvoid f() { Foo.run(); }\n")],
                from: "lib/use.dart", target: "Foo::run", imports: false,
            },
            Row {
                method: "IM", case: "Dart member getter read", value: 0.9, by: "instance-method",
                fork: "NM:6391", rust: "r/name_match/dart_scope/members/match_dart_member_read.rs:61",
                files: &[("lib/box.dart", "class Box {\n  int get area => 1;\n}\n"), ("lib/holder.dart", "import 'box.dart';\nclass Holder {\n  final Box box;\n  int f() => box.area;\n}\n")],
                from: "lib/holder.dart", target: "Box::area", imports: false,
            },
            Row {
                method: "IM", case: "method-name receiver-word guess", value: 0.65, by: "instance-method",
                fork: "NM:25535", rust: "r/name_match/method_call/method_name_strategy.rs:71",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n"), ("src/lib.rs", "pub struct ContentHash;\nimpl ContentHash {\n    pub fn bytes(&self) {}\n}\npub struct Other;\nimpl Other {\n    pub fn bytes(&self) {}\n}\npub struct Store {\n    hash_provider: fn(u8, u8) -> ContentHash,\n}\nimpl Store {\n    pub fn run(&self, x: u8) {\n        let content_hash = (self.hash_provider)(x, x);\n        content_hash.bytes();\n    }\n}\n")],
                from: "src/lib.rs", target: "ContentHash::bytes", imports: false,
            },
            Row {
                method: "IM", case: "Objective-C typed receiver", value: 0.9, by: "instance-method",
                fork: "NM:24839", rust: "r/name_match/method_call/objc_receiver_call.rs:31",
                files: &[("src/Collections.h", "@interface OFArray : OFObject\n- (id)mutableCopy;\n@end\n"), ("src/Collections.m", "#import \"Collections.h\"\n@implementation OFArray\n- (id)mutableCopy { return self; }\n@end\n"), ("src/Use.m", "#import \"Collections.h\"\n@implementation Client\n- (instancetype)initWithArcs: (OFArray *)arcs\n{\n    [arcs mutableCopy];\n    return self;\n}\n@end\n")],
                from: "src/Use.m", target: "OFArray::mutableCopy", imports: false,
            },
            Row {
                method: "IM", case: "Objective-C guessed factory class", value: 0.8, by: "instance-method",
                fork: "NM:21041", rust: "r/name_match/call_chain/match_dotted_call_chain.rs:17,80",
                files: &[("Widget.h", "@interface Widget\n- (instancetype)init;\n@end\n"), ("Widget.m", "#import \"Widget.h\"\n@implementation Widget\n- (instancetype)init { return self; }\n@end\n"), ("Use.m", "#import \"Widget.h\"\n@implementation Client\n- (void)run {\n[[Widget alloc] init];\n}\n@end\n")],
                from: "Use.m", target: "Widget::init", imports: false,
            },
            Row {
                method: "IM", case: "Objective-C factory declared return", value: 0.85, by: "instance-method",
                fork: "NM:21057", rust: "r/name_match/call_chain/match_dotted_call_chain.rs:51",
                files: &[("Engine.h", "@interface Engine\n- (void)start;\n@end\n"), ("Engine.m", "#import \"Engine.h\"\n@implementation Engine\n- (void)start { }\n@end\n"), ("Car.h", "#import \"Engine.h\"\n@interface Car\n+ (Engine *)makeEngine;\n@end\n"), ("Car.m", "#import \"Car.h\"\n@implementation Car\n+ (Engine *)makeEngine { return nil; }\n@end\n"), ("Use.m", "#import \"Car.h\"\n@implementation Client\n- (void)run {\n[[Car makeEngine] start];\n}\n@end\n")],
                from: "Use.m", target: "Engine::start", imports: false,
            },
            Row {
                method: "IM", case: "PHP this property", value: 0.9, by: "instance-method",
                fork: "NM:24436", rust: "r/name_match/php/php_this_property_call.rs:34",
                files: &[("utils/Validator.php", "<?php\nnamespace App\\Utils;\nclass Validator {\n    public function validateUsername($x) {}\n}\n"), ("controllers/AccountController.php", "<?php\nnamespace App\\Controller;\nuse App\\Utils\\Validator;\nclass AccountController {\n    public function __construct(private readonly Validator $validator) {}\n    public function check($x) {\n        $this->validator->validateUsername($x);\n    }\n}\n")],
                from: "controllers/AccountController.php", target: "App\\Utils::Validator::validateUsername", imports: false,
            },
            Row {
                method: "IM", case: "PHP typed local", value: 0.9, by: "instance-method",
                fork: "NM:24827", rust: "r/name_match/php/php_typed_receiver.rs:43",
                files: &[("entity/User.php", "<?php\nnamespace App\\Entity;\nclass User {\n    public function setFullName($n) {}\n}\n"), ("controllers/UserController.php", "<?php\nnamespace App\\Controller;\nuse App\\Entity\\User;\nclass UserController {\n    public function save($n) {\n        $user = new User();\n        $user->setFullName($n);\n    }\n}\n")],
                from: "controllers/UserController.php", target: "App\\Entity::User::setFullName", imports: false,
            },
            Row {
                method: "IM", case: "Python module-global receiver", value: 0.9, by: "instance-method",
                fork: "NM:24655", rust: "r/name_match/receiver_type/python_receiver_call.rs:65",
                files: &[("pkg/__init__.py", ""), ("pkg/settings.py", "conn = None\n\n\ndef go():\n    return conn.query()\n"), ("pkg/db.py", "class Database:\n    def query(self):\n        pass\n"), ("pkg/other.py", "class Other:\n    def query(self):\n        pass\n"), ("pkg/setup.py", "from pkg import settings\nfrom pkg.db import Database\n\n\ndef init():\n    settings.conn = Database()\n")],
                from: "pkg/settings.py", target: "Database::query", imports: true,
            },
            Row {
                method: "IM", case: "Rust scoped factory chain", value: 0.85, by: "instance-method",
                fork: "NM:20931", rust: "r/name_match/call_chain/match_scoped_call_chain.rs:32",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n"), ("src/main.rs", "struct Foo { _x: i32 }\nimpl Foo {\n    fn new() -> Foo { Foo { _x: 0 } }\n    fn bar(&self) {}\n}\nfn caller() {\n    Foo::new().bar();\n}\n")],
                from: "src/main.rs", target: "Foo::bar", imports: false,
            },
            Row {
                method: "IM", case: "Dart instance chain link", value: 0.85, by: "instance-method",
                fork: "NM:5405", rust: "r/name_match/dart_scope/chain_type/match_dart_chain_link.rs:15,54",
                files: &[("lib/context.dart", "class Context {\n  String join(String a, String b) => a + b;\n}\n"), ("lib/path.dart", "import 'context.dart';\nfinal context = createInternal();\nContext createInternal() => Context();\n"), ("lib/use.dart", "import 'path.dart' as path;\nString run(String a, String b) {\n  return path.context.join(a, b);\n}\n")],
                from: "lib/use.dart", target: "Context::join", imports: true,
            },
            Row {
                method: "IM", case: "object-path holder member", value: 0.85, by: "instance-method",
                fork: "NM:16113", rust: "r/name_match/literal_holder/match_object_path_member.rs:14,58",
                files: &[("test/Router.js", "function Router() {}\ndescribe('.handle', function () {\n  it('should dispatch', function (done) {\n    var router = new Router();\n    router.route('/foo').get(function (req, res) {\n      res.send('foo');\n    });\n    var res = {\n      send: function (val) {\n        done();\n      }\n    };\n  });\n});\n")],
                from: "test/Router.js", target: "res::send", imports: false,
            },
            Row {
                method: "IM", case: "object-literal local binding", value: 0.85, by: "instance-method",
                fork: "NM:15618", rust: "r/name_match/literal_holder/resolve_object_literal_binding.rs:18,89",
                files: &[("three.js", "function Vs(a){ return a; }\nfunction Hs(a,b){ return b; }\nconst Ws={clone:Vs,merge:Hs};\nfunction Tl(x){ return Ws.clone(x); }\n")],
                from: "three.js", target: "Vs", imports: false,
            },
            Row {
                method: "IM", case: "TypeScript this field", value: 0.85, by: "instance-method",
                fork: "NM:31053", rust: "r/name_match/ts_this_field/ts_field_call.rs:14,55",
                files: &[("src/same_file.ts", include_str!("../ts_this_field_bases_rits/same_file.ts"))],
                from: "src/same_file.ts", target: "Mailer::send", imports: false,
            },
            Row {
                method: "IM", case: "C++ typed receiver", value: 0.9, by: "instance-method",
                fork: "NM:18488", rust: "r/cpp/receiver/match_cpp_receiver_call.rs:55",
                files: &[("include/argparse.hpp", "namespace argparse {\nclass ArgumentParser {\npublic:\n  void parse_args(int argc) {}\n};\n}\n"), ("samples/main.cpp", "#include \"../include/argparse.hpp\"\nint main(int argc, char *argv[]) {\n  argparse::ArgumentParser program;\n  program.parse_args(argc);\n}\n")],
                from: "samples/main.cpp", target: "argparse::ArgumentParser::parse_args", imports: false,
            },
            Row {
                method: "IM", case: "C++ call chain", value: 0.85, by: "instance-method",
                fork: "NM:20881", rust: "r/cpp/receiver/match_cpp_call_chain.rs:68",
                files: &[("include/argparse.hpp", "namespace argparse {\nclass Argument {\npublic:\n  Argument &flag() { return *this; }\n};\nclass ArgumentParser {\npublic:\n  Argument &add_argument(const char *name) { return argument; }\n};\n}\n"), ("samples/main.cpp", "#include \"../include/argparse.hpp\"\nint main() {\n  argparse::ArgumentParser program;\n  program.add_argument(\"--foo\").flag();\n}\n")],
                from: "samples/main.cpp", target: "argparse::Argument::flag", imports: false,
            },
            Row {
                method: "IM", case: "Java static field receiver", value: 0.9, by: "instance-method",
                fork: "NM:21734", rust: "r/name_match/jvm_receiver/match_java_static_field_call.rs:25,118",
                files: &[("Service.java", "class Service {\n  void execute() {}\n}\n"), ("Registry.java", "class Registry {\n  static Service INSTANCE = new Service();\n}\n"), ("Client.java", "class Client {\n  void go() {\n    Registry.INSTANCE.execute();\n  }\n}\n")],
                from: "Client.java", target: "Service::execute", imports: false,
            },
            Row {
                method: "IM", case: "JVM receiver declared type", value: 0.9, by: "instance-method",
                fork: "NM:25066", rust: "r/name_match/jvm_receiver/match_jvm_receiver_call.rs:24,83",
                files: &[("Service.java", "class Service {\n  void execute() {}\n}\n"), ("Client.java", "class Client {\n  void go(Service service) {\n    service.execute();\n  }\n}\n")],
                from: "Client.java", target: "Service::execute", imports: false,
            },
            Row {
                method: "IM", case: "Python subclass-only method", value: 0.8, by: "instance-method",
                fork: "NM:28533", rust: "r/python/attr_call/python_subclass_method.rs:31",
                files: &[("classes.py", "class Base:\n    pass\n\nclass Child(Base):\n    def execute(self):\n        pass\n\nclass Owner:\n    h: Base\n    def invoke(self):\n        self.h.execute()\n")],
                from: "classes.py", target: "Child::execute", imports: false,
            },
            Row {
                method: "IM", case: "Python fixture typed receiver", value: 0.9, by: "instance-method",
                fork: "NM:24639,24839", rust: "r/name_match/receiver_type/python_receiver_call.rs:51",
                files: &[("tests/conftest.py", "import pytest\n\n@pytest.fixture\ndef runner():\n    return CliRunner()\n"), ("tests/test_cli.py", "def test_x(runner):\n    runner.invoke()\n"), ("cli.py", "class CliRunner:\n    def invoke(self):\n        pass\n")],
                from: "tests/test_cli.py", target: "CliRunner::invoke", imports: false,
            },
            Row {
                method: "IM", case: "C++ implicit this", value: 0.9, by: "instance-method",
                fork: "NM:18742", rust: "r/cpp/receiver/match_cpp_receiver_call.rs:55",
                files: &[("parser.hpp", "class Parser {\npublic:\n  void help() {}\n  Parser() {\n    help();\n  }\n};\n")],
                from: "parser.hpp", target: "Parser::help", imports: false,
            },
            Row {
                method: "QN", case: "C++ local constructor", value: 0.9, by: "qualified-name",
                fork: "cpp-constructor.ts:138", rust: "r/cpp/receiver/match_cpp_constructor.rs:170",
                files: &[("string.cpp", "namespace doctest {\nclass String { public: String(); };\nString::String() {}\nbool parse() {\n  String parsedValue;\n  return false;\n}\n}\n")],
                from: "string.cpp", target: "doctest::String::String", imports: false,
            },
            Row {
                method: "Exact", case: "C sole visible tail", value: 0.7, by: "exact-match",
                fork: "cpp-supertypes.ts:186", rust: "r/cpp/match_cpp_declared_type.rs:56",
                files: &[("a.c", "struct Holder { struct T *value; };\n"), ("b.h", "struct Outer { struct T { int value; } inner; };\n")],
                from: "a.c", target: "Outer::T", imports: false,
            },
            Row {
                method: "IM", case: "PHP typed receiver fallback", value: 0.9, by: "instance-method",
                fork: "NM:24839", rust: "r/name_match/php/php_typed_receiver.rs:50",
                files: &[("caller.php", "<?php\nnamespace App;\nclass C {\n    function run(Magic $magic) {\n        $magic->go();\n    }\n}\n"), ("magic.php", "<?php\nnamespace App;\nclass Magic {\n    function __call($n, $a) {}\n}\n"), ("other.php", "<?php\nnamespace Other;\nclass Magic {\n    function go() {}\n}\n")],
                from: "caller.php", target: "Other::Magic::go", imports: false,
            },
            Row {
                method: "IM", case: "PHP this property fallback", value: 0.9, by: "instance-method",
                fork: "NM:24442", rust: "r/name_match/php/php_this_property_call.rs:36",
                files: &[("caller.php", "<?php\nnamespace App;\nclass A {\n    public function __construct(private Logger $logger) {}\n    function run() {\n        $this->logger->log();\n    }\n}\n"), ("logger.php", "<?php\nnamespace Lib;\nclass Logger {\n    function log() {}\n}\n")],
                from: "caller.php", target: "Lib::Logger::log", imports: false,
            },
            Row {
                method: "IM", case: "Python typed local receiver", value: 0.9, by: "instance-method",
                fork: "NM:24588,24839", rust: "r/name_match/receiver_type/python_receiver_call.rs:46; r/name_match/method_call/typed_receiver_call.rs:137",
                files: &[("handler.py", "class Handler:\n    def execute(self):\n        pass\n"), ("use.py", "from handler import Handler\n\ndef invoke():\n    handler = Handler()\n    handler.execute()\n")],
                from: "use.py", target: "Handler::execute", imports: false,
            },
            Row {
                method: "Exact", case: "C includer's declared type", value: 0.7, by: "exact-match",
                fork: "cpp-supertypes.ts:186", rust: "r/cpp/match_cpp_declared_type.rs:61",
                files: &[("src/kvstore.h", "typedef struct _kvstore kvstore;\n"), ("src/kvstore.c", "#include \"kvstore.h\"\nstruct _kvstore {};\n")],
                from: "src/kvstore.h", target: "_kvstore", imports: false,
            },
        ];
        check(rows, |row| {
            if matches!(row.case, "C++ local constructor" | "C sole visible tail") {
    use ::resolve_driver::ReferenceResolver;
                use resolve_context_memory::MemoryContext;
                use resolve_base_model::context::ResolutionContext;
                use ::resolve_base_model::test_support::uref;
                use shared_model::fixtures::node;
                use ::shared_model::{EdgeKind, Language, NodeKind};

                let mut ctx = MemoryContext::default();
                for (path, text) in row.files {
                    ctx.add_file(path, text);
                }
                let (language, kind, name, line) = if row.case == "C++ local constructor" {
                    ctx.add_node(node("owner", NodeKind::Class, "String", "doctest::String", row.from, Language::Cpp, 2));
                    let mut constructor = node("target", NodeKind::Method, "String", row.target, row.from, Language::Cpp, 3);
                    constructor.signature = Some("()".into());
                    ctx.add_node(constructor);
                    ctx.add_node(node("caller", NodeKind::Function, "parse", "doctest::parse", row.from, Language::Cpp, 4));
                    (Language::Cpp, EdgeKind::Calls, "String::String/0", 5)
                } else {
                    ctx.add_node(node("caller", NodeKind::Struct, "Holder", "Holder", row.from, Language::C, 1));
                    ctx.add_node(node("target", NodeKind::Struct, "T", row.target, "b.h", Language::C, 1));
                    (Language::C, EdgeKind::References, "T", 1)
                };
                let reference = uref("caller", name, kind.into(), row.from, language, line);
                let resolver = ReferenceResolver::new(&ctx);
                return resolver.create_edges(&resolver.resolve_one(&reference).into_iter().collect::<Vec<_>>())
                    .into_iter()
                    .filter(|edge| ctx.get_node_by_id(&edge.target).is_some_and(|n| n.qualified_name == row.target))
                    .filter_map(|edge| {
                        let metadata = edge.metadata?;
                        Some((metadata.get("confidence")?.as_f64()?, metadata.get("resolvedBy")?.as_str()?.to_owned()))
                    })
                    .collect();
            }
            if !row.files.iter().any(|(path, _)| path.ends_with(".m")) {
                return store_found(row);
            }
            let index = crate::support::synth_index::SynthIndex::new(row.files, row.imports);
            let mut seen: Vec<(f64, String)> = index
                .store()
                .nodes_by_file(row.from)
                .unwrap()
                .iter()
                .flat_map(|source| index.store().edges_out(&source.id, &[]).unwrap())
                .filter_map(|edge| {
                    let target = index.store().node_by_id(&edge.target).unwrap()?;
                    if target.qualified_name != row.target {
                        return None;
                    }
                    let metadata = edge.metadata.as_ref()?;
                    Some((
                        metadata.get("confidence")?.as_f64()?,
                        metadata.get("resolvedBy")?.as_str()?.to_owned(),
                    ))
                })
                .collect();
            seen.sort_by(|a, b| a.partial_cmp(b).expect("no NaN confidence"));
            seen.dedup();
            seen
        });
    }),
];
