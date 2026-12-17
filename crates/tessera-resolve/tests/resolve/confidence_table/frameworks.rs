//! Confidence of framework resolutions through extraction and a real store.

use super::{check, edges_to, Row};
use crate::frameworks_support::{hand_node, reference, store_run_with_refs};
use ::shared_model::{EdgeKind, NodeKind, ReferenceKind};
use crate::support::store_index::StoreIndex;
use ::resolve_frameworks::{extract_frameworks, FrameworkRegistry};
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_confidence_frameworks", || {
        let rows: &[Row] = &[
            Row {
                method: "Framework", case: "Rust service convention", value: 0.8, by: "framework",
                fork: "fw/rust.ts:54", rust: "r/frameworks/rust/resolve_rust.rs:22",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n"), ("src/main.rs", "#[cfg(unix)]\nstruct UserService;\n#[cfg(windows)]\nstruct UserService;\nfn main() { Router::new().route(\"/users\", get(UserService)); }\n")],
                from: "src/main.rs", target: "UserService", imports: false,
            },
            Row {
                method: "Framework", case: "Rust model convention", value: 0.7, by: "framework",
                fork: "fw/rust.ts:67", rust: "r/frameworks/rust/resolve_rust.rs:24",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n"), ("src/main.rs", "#[cfg(unix)]\nstruct Account;\n#[cfg(windows)]\nstruct Account;\nfn main() { Router::new().route(\"/users\", get(Account)); }\n")],
                from: "src/main.rs", target: "Account", imports: false,
            },
            Row {
                method: "Framework", case: "SwiftUI view", value: 0.85, by: "framework",
                fork: "fw/swift.ts:53", rust: "r/frameworks/swift/resolve_swiftui.rs:30",
                files: &[("App/Caller.swift", "import SwiftUI\nfunc caller() { _ = HomeView() }\n"), ("App/A/HomeView.swift", "struct HomeView {}\n"), ("App/B/HomeView.swift", "struct HomeView {}\n"), ("App/C/HomeView.swift", "struct HomeView {}\n")],
                from: "App/Caller.swift", target: "HomeView", imports: false,
            },
            Row {
                method: "Framework", case: "SwiftUI view model", value: 0.85, by: "framework",
                fork: "fw/swift.ts:66", rust: "r/frameworks/swift/resolve_swiftui.rs:50",
                files: &[("App/Caller.swift", "import SwiftUI\nfunc caller() { _ = AccountViewModel() }\n"), ("App/A/AccountViewModel.swift", "class AccountViewModel {}\n"), ("App/B/AccountViewModel.swift", "class AccountViewModel {}\n"), ("App/C/AccountViewModel.swift", "class AccountViewModel {}\n")],
                from: "App/Caller.swift", target: "AccountViewModel", imports: false,
            },
            Row {
                method: "Framework", case: "SwiftUI model", value: 0.7, by: "framework",
                fork: "fw/swift.ts:79", rust: "r/frameworks/swift/resolve_swiftui.rs:61",
                files: &[("App/Caller.swift", "import SwiftUI\nfunc caller() { _ = Account() }\n"), ("App/A/Account.swift", "struct Account {}\n"), ("App/B/Account.swift", "struct Account {}\n"), ("App/C/Account.swift", "struct Account {}\n")],
                from: "App/Caller.swift", target: "Account", imports: false,
            },
            Row {
                method: "Framework", case: "UIKit controller", value: 0.85, by: "framework",
                fork: "fw/swift.ts:122", rust: "r/frameworks/swift/resolve_uikit.rs:25",
                files: &[("App/Caller.swift", "import UIKit\nfunc caller() { _ = SettingsViewController() }\n"), ("App/A/SettingsViewController.swift", "class SettingsViewController {}\n"), ("App/B/SettingsViewController.swift", "class SettingsViewController {}\n"), ("App/C/SettingsViewController.swift", "class SettingsViewController {}\n")],
                from: "App/Caller.swift", target: "SettingsViewController", imports: false,
            },
            Row {
                method: "Framework", case: "UIKit view", value: 0.8, by: "framework",
                fork: "fw/swift.ts:135", rust: "r/frameworks/swift/resolve_uikit.rs:31",
                files: &[("App/Caller.swift", "import UIKit\nfunc caller() { _ = ProfileView() }\n"), ("App/A/ProfileView.swift", "class ProfileView {}\n"), ("App/B/ProfileView.swift", "class ProfileView {}\n"), ("App/C/ProfileView.swift", "class ProfileView {}\n")],
                from: "App/Caller.swift", target: "ProfileView", imports: false,
            },
            Row {
                method: "Framework", case: "UIKit cell", value: 0.85, by: "framework",
                fork: "fw/swift.ts:148", rust: "r/frameworks/swift/resolve_uikit.rs:43",
                files: &[("App/Caller.swift", "import UIKit\nfunc caller() { _ = PhotoCell() }\n"), ("App/A/PhotoCell.swift", "class PhotoCell {}\n"), ("App/B/PhotoCell.swift", "class PhotoCell {}\n"), ("App/C/PhotoCell.swift", "class PhotoCell {}\n")],
                from: "App/Caller.swift", target: "PhotoCell", imports: false,
            },
            Row {
                method: "Framework", case: "Vapor controller", value: 0.85, by: "framework",
                fork: "fw/swift.ts:223", rust: "r/frameworks/swift/resolve_vapor.rs:35",
                files: &[("App/Caller.swift", "import Vapor\nfunc caller() { _ = SearchController() }\n"), ("App/A/SearchController.swift", "class SearchController {}\n"), ("App/B/SearchController.swift", "class SearchController {}\n"), ("App/C/SearchController.swift", "class SearchController {}\n")],
                from: "App/Caller.swift", target: "SearchController", imports: false,
            },
            Row {
                method: "Framework", case: "Vapor model", value: 0.75, by: "framework",
                fork: "fw/swift.ts:236", rust: "r/frameworks/swift/resolve_vapor.rs:47",
                files: &[("App/Caller.swift", "import Vapor\nfunc caller() { _ = Todo() }\n"), ("App/A/Todo.swift", "class Todo {}\n"), ("App/B/Todo.swift", "class Todo {}\n"), ("App/C/Todo.swift", "class Todo {}\n")],
                from: "App/Caller.swift", target: "Todo", imports: false,
            },
            Row {
                method: "Framework", case: "Vapor middleware", value: 0.8, by: "framework",
                fork: "fw/swift.ts:249", rust: "r/frameworks/swift/resolve_vapor.rs:58",
                files: &[("App/Caller.swift", "import Vapor\nfunc caller() { _ = Auth2Middleware() }\n"), ("App/A/Auth2Middleware.swift", "struct Auth2Middleware {}\n"), ("App/B/Auth2Middleware.swift", "struct Auth2Middleware {}\n"), ("App/C/Auth2Middleware.swift", "struct Auth2Middleware {}\n")],
                from: "App/Caller.swift", target: "Auth2Middleware", imports: false,
            },
            Row {
                method: "Framework", case: "Terraform ancestor provider", value: 0.9, by: "framework",
                fork: "fw/terraform.ts:102", rust: "r/frameworks/terraform/resolve_terraform.rs:32",
                files: &[("infra/provider.tf", "provider \"aws\" {\n  alias = \"east\"\n}\n"), ("infra/child/main.tf", "resource \"aws_instance\" \"web\" {\n  provider = aws.east\n}\n")],
                from: "infra/child/main.tf", target: "provider.aws.east", imports: false,
            },
            Row {
                method: "Framework", case: "Swift call to Objective-C", value: 0.6, by: "framework",
                fork: "fw/swift-objc.ts:198", rust: "r/frameworks/swift_objc/resolve_swift_call_to_objc.rs:20",
                files: &[("Sources/Caller.swift", "import Foundation\nfunc load(cache: Cache) {\n    _ = cache.fetchEntry(forKey: \"x\")\n}\n"), ("Sources/Cache.h", "@interface Cache : NSObject\n- (id)fetchEntryForKey:(NSString *)key;\n@end\n"), ("Sources/Cache.m", "@implementation Cache\n- (id)fetchEntryForKey:(NSString *)key { return nil; }\n@end\n")],
                from: "Sources/Caller.swift", target: "fetchEntryForKey:", imports: false,
            },
            Row {
                method: "Framework", case: "Objective-C call to Swift", value: 0.6, by: "framework",
                fork: "fw/swift-objc.ts:239", rust: "r/frameworks/swift_objc/resolve_objc_call_to_swift.rs:29",
                files: &[("Sources/Chart.swift", "import UIKit\nclass Chart {\n    @objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n}\n"), ("Sources/Caller.m", "#import \"App-Swift.h\"\n@implementation Caller\n- (void)drawChart {\n    [self animateWithXAxisDuration:1 yAxisDuration:1];\n}\n@end\n")],
                from: "Sources/Caller.m", target: "Chart::animate", imports: false,
            },
            Row {
                method: "Framework", case: "Vue route layout", value: 0.95, by: "framework",
                fork: "fw/vue-router.ts:485", rust: "r/frameworks/vue_router/resolve_vue_router.rs:24",
                files: &[("package.json", r#"{"dependencies":{"vue":"3","vue-router":"4"}}"#), ("src/router/index.js", "import { createRouter } from 'vue-router';\nimport Layout from '@/layout/Layout.vue';\nconst routes = [{ path: '/admin', component: Layout, redirect: '/admin/users', children: [{ path: 'users', component: () => import('@/views/Users.vue') }] }];\n"), ("src/layout/Layout.vue", "<template><router-view /></template>\n"), ("src/views/Users.vue", "<template><div>Users</div></template>\n")],
                from: "src/router/index.js", target: "src/layout/Layout.vue::Layout", imports: false,
            },
            Row {
                method: "Framework", case: "Terraform remote output", value: 0.9, by: "framework",
                fork: "fw/terraform.ts:184", rust: "r/frameworks/terraform/resolve_remote_output.rs:60",
                files: &[("components/eks/main.tf", "module \"vpc\" {\n  source = \"cloudposse/stack-config/yaml//modules/remote-state\"\n  component = \"vpc\"\n}\noutput \"selected\" {\n  value = module.vpc.outputs.vpc_id\n}\n"), ("components/vpc/outputs.tf", "output \"vpc_id\" {\n  value = \"example\"\n}\n")],
                from: "components/eks/main.tf", target: "output.vpc_id", imports: false,
            },
            Row {
                method: "Framework", case: "Astro page component", value: 0.95, by: "framework",
                fork: "fw/page-component.ts:43", rust: "r/frameworks/astro/resolve_page_component.rs:10,26",
                files: &[("package.json", r#"{"dependencies":{"astro":"4.0.0"}}"#), ("src/pages/index.astro", "---\nconst title = 'Home';\n---\n<h1>{title}</h1>\n")],
                from: "src/pages/index.astro", target: "src/pages/index.astro::index", imports: false,
            },
            Row {
                method: "Framework", case: "Spring route handler", value: 0.95, by: "framework",
                fork: "fw/java.ts:67", rust: "r/frameworks/spring/resolve_spring.rs:14",
                files: &[("build.gradle", "plugins { id 'org.springframework.boot' version '3.2.0' }\n"), ("src/main/java/demo/OwnerController.java", "package demo;\n@RestController\n@RequestMapping(\"/owners\")\npublic class OwnerController {\n    @GetMapping(\"/{id}\")\n    public String show() { return \"owner\"; }\n}\n")],
                from: "src/main/java/demo/OwnerController.java", target: "demo::OwnerController::show", imports: false,
            },
            Row {
                method: "Framework", case: "Vapor route handler", value: 0.9, by: "framework",
                fork: "fw/swift.ts:213", rust: "r/frameworks/swift/resolve_vapor.rs:27",
                files: &[("Sources/App/routes.swift", "import Vapor\nfunc routes(_ app: Application) throws {\n    app.get(\"hello\", use: hello)\n}\nfunc hello(req: Request) -> String { \"hi\" }\n")],
                from: "Sources/App/routes.swift", target: "hello", imports: false,
            },
            Row {
                method: "Framework", case: "SvelteKit navigation", value: 0.95, by: "framework",
                fork: "fw/sveltekit-router.ts:175", rust: "r/frameworks/sveltekit_router/resolve_sveltekit_navigation.rs:53",
                files: &[("package.json", r#"{"devDependencies":{"@sveltejs/kit":"^2.0.0","svelte":"^5.0.0"}}"#), ("src/routes/login/+page.svelte", "<h1>Login</h1>\n"), ("src/lib/nav.js", "import { goto } from '$app/navigation';\nexport function leave() { goto('/login'); }\n")],
                from: "src/lib/nav.js", target: "src/routes/login/+page.svelte::route:/login", imports: false,
            },
            Row {
                method: "Framework", case: "Vue route component", value: 0.95, by: "framework",
                fork: "fw/vue-router.ts:497", rust: "r/frameworks/vue_router/resolve_vue_router.rs:29",
                files: &[("package.json", r#"{"dependencies":{"vue":"3","vue-router":"4"}}"#), ("src/router/index.js", "import { createRouter, createWebHistory } from 'vue-router';\nconst router = createRouter({ history: createWebHistory(), routes: [\n  { name: 'home', path: '/', component: () => import('@/views/Home') }\n] });\n"), ("src/views/Home.vue", "<template><div>Home</div></template>\n<script setup>\nconst x = 1;\n</script>\n")],
                from: "src/router/index.js", target: "src/views/Home.vue::Home", imports: false,
            },
            Row {
                method: "Framework", case: "Vue named navigation", value: 0.95, by: "framework",
                fork: "fw/vue-router.ts:520", rust: "r/frameworks/vue_router/resolve_vue_navigation.rs:42",
                files: &[("package.json", r#"{"dependencies":{"vue":"3","vue-router":"4"}}"#), ("src/router/index.js", "import { createRouter, createWebHistory } from 'vue-router';\nconst router = createRouter({ history: createWebHistory(), routes: [\n  { name: 'home', path: '/', component: () => import('@/views/Home') }\n] });\n"), ("src/views/Home.vue", "<template><div>Home</div></template>\n<script setup>\nimport { useRouter } from 'vue-router';\nconst router = useRouter();\nfunction goTo() { router.push({ name: 'home' }); }\n</script>\n")],
                from: "src/views/Home.vue", target: "src/router/index.js::route:/", imports: false,
            },
            Row {
                method: "Framework", case: "Rust handler convention", value: 0.8, by: "framework",
                fork: "fw/rust.ts:41", rust: "r/frameworks/rust/resolve_rust.rs:21,35",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n"), ("src/main.rs", "#[cfg(unix)]\nasync fn list_handler() {}\n#[cfg(windows)]\nasync fn list_handler() {}\nfn main() {\n    Router::new().route(\"/users\", get(list_handler));\n}\n")],
                from: "src/main.rs", target: "list_handler", imports: false,
            },
            Row {
                method: "Framework", case: "Spring unique config key", value: 0.9, by: "framework",
                fork: "fw/java.ts:119", rust: "r/frameworks/spring/resolve_config_key.rs:39",
                files: &[("build.gradle", "plugins { id 'org.springframework.boot' version '3.2.0' }\n"), ("src/main/java/demo/DatabaseConfig.java", "package demo;\npublic class DatabaseConfig {\n    @Value(\"${spring.datasource.url}\")\n    private String url;\n}\n"), ("src/main/resources/application.properties", "spring.datasource.url=jdbc:example\n")],
                from: "src/main/java/demo/DatabaseConfig.java", target: "spring.datasource.url", imports: false,
            },
            Row {
                method: "Framework", case: "Spring config prefix", value: 0.85, by: "framework",
                fork: "fw/java.ts:88", rust: "r/frameworks/spring/resolve_config_prefix.rs:18",
                files: &[("build.gradle", "plugins { id 'org.springframework.boot' version '3.2.0' }\n"), ("src/main/java/demo/DatabaseConfig.java", "package demo;\n@ConfigurationProperties(prefix = \"spring.datasource\")\npublic class DatabaseConfig {}\n"), ("src/main/resources/application.properties", "spring.datasource.url=jdbc:example\n")],
                from: "src/main/java/demo/DatabaseConfig.java", target: "spring.datasource.url", imports: false,
            },
            Row {
                method: "Framework", case: "CICS transaction id", value: 0.85, by: "framework",
                fork: "fw/cics.ts:88", rust: "r/frameworks/cics/cics_framework.rs:45",
                files: &[("src/DEST.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. DEST.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01  WS-TRANID PIC X(04) VALUE 'CC00'.\n       PROCEDURE DIVISION.\n       P1.\n           STOP RUN.\n"), ("src/CALLER.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CALLER.\n       PROCEDURE DIVISION.\n       P1.\n           EXEC CICS RETURN TRANSID('CC00') END-EXEC.\n")],
                from: "src/CALLER.cbl", target: "DEST", imports: false,
            },
            Row {
                method: "Framework", case: "Terraform same directory variable", value: 0.95, by: "framework",
                fork: "fw/terraform.ts:79", rust: "r/frameworks/terraform/resolve_terraform.rs:20",
                files: &[("infra/vars.tf", "variable \"region\" {\n  type = string\n}\n"), ("infra/main.tf", "output \"selected\" {\n  value = var.region\n}\n")],
                from: "infra/main.tf", target: "var.region", imports: false,
            },
            Row {
                method: "Framework", case: "Terraform tfvars ancestor variable", value: 0.9, by: "framework",
                fork: "fw/terraform.ts:90", rust: "r/frameworks/terraform/resolve_terraform.rs:25",
                files: &[("infra/vars.tf", "variable \"region\" {\n  type = string\n}\n"), ("infra/env/prod.tfvars", "region = \"west\"\n")],
                from: "infra/env/prod.tfvars", target: "var.region", imports: false,
            },
            Row {
                method: "Framework", case: "Terraform scoped module entry", value: 0.95, by: "framework",
                fork: "fw/terraform.ts:202", rust: "r/frameworks/terraform/resolve_scoped_module_ref.rs:54",
                files: &[("infra/app/main.tf", "module \"network\" {\n  source = \"../network\"\n}\n"), ("infra/network/main.tf", "variable \"region\" {\n  type = string\n}\n")],
                from: "infra/app/main.tf", target: "infra/network/main.tf", imports: false,
            },
            Row {
                method: "Framework", case: "ASP.NET controller", value: 0.85, by: "framework",
                fork: "fw/csharp.ts:80", rust: "r/frameworks/aspnet/resolve_aspnet.rs:32",
                files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/Controllers/ShopController.cs", "public class ShopController {}\n"), ("App/Other1/ShopController.cs", "public class ShopController {}\n"), ("App/Other2/ShopController.cs", "public class ShopController {}\n"), ("App/Pages/Index.razor", "<ShopController />\n")],
                from: "App/Pages/Index.razor", target: "ShopController", imports: false,
            },
            Row {
                method: "Framework", case: "ASP.NET service", value: 0.85, by: "framework",
                fork: "fw/csharp.ts:93", rust: "r/frameworks/aspnet/resolve_aspnet.rs:33",
                files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/Services/ShopService.cs", "public class ShopService {}\n"), ("App/Other1/ShopService.cs", "public class ShopService {}\n"), ("App/Other2/ShopService.cs", "public class ShopService {}\n"), ("App/Pages/Index.razor", "<ShopService />\n")],
                from: "App/Pages/Index.razor", target: "ShopService", imports: false,
            },
            Row {
                method: "Framework", case: "ASP.NET I-prefix interface", value: 0.85, by: "framework",
                fork: "fw/csharp.ts:93", rust: "r/frameworks/aspnet/resolve_aspnet.rs:33",
                files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/Services/IShop.cs", "public interface IShop {}\n"), ("App/Other1/IShop.cs", "public interface IShop {}\n"), ("App/Other2/IShop.cs", "public interface IShop {}\n"), ("App/Pages/Index.razor", "<IShop />\n")],
                from: "App/Pages/Index.razor", target: "IShop", imports: false,
            },
            Row {
                method: "Framework", case: "ASP.NET repository", value: 0.85, by: "framework",
                fork: "fw/csharp.ts:106", rust: "r/frameworks/aspnet/resolve_aspnet.rs:34",
                files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/Repositories/ShopRepository.cs", "public class ShopRepository {}\n"), ("App/Other1/ShopRepository.cs", "public class ShopRepository {}\n"), ("App/Other2/ShopRepository.cs", "public class ShopRepository {}\n"), ("App/Pages/Index.razor", "<ShopRepository />\n")],
                from: "App/Pages/Index.razor", target: "ShopRepository", imports: false,
            },
            Row {
                method: "Framework", case: "ASP.NET model", value: 0.7, by: "framework",
                fork: "fw/csharp.ts:119", rust: "r/frameworks/aspnet/resolve_aspnet.rs:35",
                files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/Models/Shop.cs", "public class Shop {}\n"), ("App/Other1/Shop.cs", "public class Shop {}\n"), ("App/Other2/Shop.cs", "public class Shop {}\n"), ("App/Pages/Index.razor", "<Shop />\n")],
                from: "App/Pages/Index.razor", target: "Shop", imports: false,
            },
            Row {
                method: "Framework", case: "ASP.NET ViewModel with digit", value: 0.8, by: "framework",
                fork: "fw/csharp.ts:132", rust: "r/frameworks/aspnet/resolve_aspnet.rs:36",
                files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/ViewModels/Shop2ViewModel.cs", "public class Shop2ViewModel {}\n"), ("App/Other1/Shop2ViewModel.cs", "public class Shop2ViewModel {}\n"), ("App/Other2/Shop2ViewModel.cs", "public class Shop2ViewModel {}\n"), ("App/Pages/Index.razor", "<Shop2ViewModel />\n")],
                from: "App/Pages/Index.razor", target: "Shop2ViewModel", imports: false,
            },
            Row {
                method: "Framework", case: "ASP.NET Dto with digit", value: 0.8, by: "framework",
                fork: "fw/csharp.ts:132", rust: "r/frameworks/aspnet/resolve_aspnet.rs:36",
                files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/DTOs/Shop2Dto.cs", "public class Shop2Dto {}\n"), ("App/Other1/Shop2Dto.cs", "public class Shop2Dto {}\n"), ("App/Other2/Shop2Dto.cs", "public class Shop2Dto {}\n"), ("App/Pages/Index.razor", "<Shop2Dto />\n")],
                from: "App/Pages/Index.razor", target: "Shop2Dto", imports: false,
            },
            Row {
                method: "Framework", case: "Svelte lib alias", value: 0.9, by: "framework",
                fork: "fw/svelte.ts:119", rust: "r/frameworks/svelte/resolve_svelte_lib_alias.rs:13",
                files: &[("package.json", r#"{"dependencies":{"svelte":"5"}}"#), ("src/routes/page.js", "import { greet } from '$lib/greet';\nexport function page() { return greet(); }\n"), ("src/lib/greet.js", "export function greet() { return 1; }\n")],
                from: "src/routes/page.js", target: "src/lib/greet.js", imports: true,
            },
            Row {
                method: "Framework", case: "SvelteKit app module", value: 1.0, by: "framework",
                fork: "fw/svelte.ts:132", rust: "r/frameworks/svelte/resolve_sveltekit_module.rs:22",
                files: &[("package.json", r#"{"dependencies":{"svelte":"5"}}"#), ("src/routes/page.js", "import { goto } from '$app/navigation';\nexport function page() { goto('/'); }\n")],
                from: "src/routes/page.js", target: "src/routes/page.js", imports: true,
            },
            Row {
                method: "Framework", case: "SvelteKit env module", value: 1.0, by: "framework",
                fork: "fw/svelte.ts:132", rust: "r/frameworks/svelte/resolve_sveltekit_module.rs:22",
                files: &[("package.json", r#"{"dependencies":{"svelte":"5"}}"#), ("src/routes/page.js", "import { SECRET } from '$env/static/private';\nexport function page() { return SECRET; }\n")],
                from: "src/routes/page.js", target: "src/routes/page.js", imports: true,
            },
            Row {
                method: "Framework", case: "Astro global", value: 1.0, by: "framework",
                fork: "fw/astro.ts:63", rust: "r/frameworks/astro/resolve_astro.rs:24",
                files: &[("package.json", r#"{"dependencies":{"astro":"4"}}"#), ("src/components/Card.astro", "---\nAstro.redirect('/');\n---\n<h1>Card</h1>\n"), ("src/lib/Astro.ts", "export class Astro {}\n")],
                from: "src/components/Card.astro", target: "src/components/Card.astro::Card", imports: false,
            },
            Row {
                method: "Framework", case: "Astro virtual module", value: 1.0, by: "framework",
                fork: "fw/astro.ts:74", rust: "r/frameworks/astro/resolve_astro.rs:24",
                files: &[("package.json", r#"{"dependencies":{"astro":"4"}}"#), ("src/components/Card.astro", "---\nimport { getEntry } from 'astro:content';\n---\n<h1>Card</h1>\n")],
                from: "src/components/Card.astro", target: "src/components/Card.astro", imports: true,
            },
            Row {
                method: "Framework", case: "Astro component", value: 0.8, by: "framework",
                fork: "fw/astro.ts:95", rust: "r/frameworks/astro/resolve_astro.rs:27",
                files: &[("package.json", r#"{"dependencies":{"astro":"4"}}"#), ("src/pages/index.astro", "---\n---\n<Card />\n"), ("src/pages/_ui/Card.astro", "<h1>Card</h1>\n"), ("src/a/Card.astro", "<h1>Card</h1>\n"), ("src/b/Card.astro", "<h1>Card</h1>\n")],
                from: "src/pages/index.astro", target: "src/pages/_ui/Card.astro::Card", imports: false,
            },
            Row {
                method: "Framework", case: "Rust workspace module", value: 0.95, by: "framework",
                fork: "fw/rust.ts:85", rust: "r/frameworks/rust/resolve_rust.rs:41",
                files: &[("Cargo.toml", "[workspace]\nmembers = [\"crates/widget\"]\n"), ("crates/widget/Cargo.toml", "[package]\nname = \"widget\"\nversion = \"0.1.0\"\n"), ("crates/widget/src/lib.rs", "pub fn widget() {}\n"), ("src/main.rs", "fn main() { Router::new().route(\"/\", get(widget)); }\n")],
                from: "src/main.rs", target: "crates/widget/src/lib.rs", imports: false,
            },
            Row {
                method: "Framework", case: "Rust local module", value: 0.6, by: "framework",
                fork: "fw/rust.ts:85", rust: "r/frameworks/rust/resolve_rust.rs:41",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n"), ("src/widget.rs", "pub fn widget() {}\n"), ("src/main.rs", "fn main() { Router::new().route(\"/\", get(widget)); }\n")],
                from: "src/main.rs", target: "src/widget.rs", imports: false,
            },
            Row {
                method: "Framework", case: "Spring service", value: 0.85, by: "framework",
                fork: "fw/java.ts:153", rust: "r/frameworks/spring/resolve_spring_convention.rs:38",
                files: &[("build.gradle", "plugins { id 'org.springframework.boot' }\n"), ("src/Caller.java", "class Caller { void run() { new ShopService(); } }\n"), ("src/services/ShopService.java", "class ShopService {}\n"), ("src/a/ShopService.java", "class ShopService {}\n"), ("src/b/ShopService.java", "class ShopService {}\n")],
                from: "src/Caller.java", target: "ShopService", imports: false,
            },
            Row {
                method: "Framework", case: "Spring repository", value: 0.85, by: "framework",
                fork: "fw/java.ts:166", rust: "r/frameworks/spring/resolve_spring_convention.rs:39",
                files: &[("build.gradle", "plugins { id 'org.springframework.boot' }\n"), ("src/Caller.java", "class Caller { void run() { new ShopRepository(); } }\n"), ("src/repository/ShopRepository.java", "class ShopRepository {}\n"), ("src/a/ShopRepository.java", "class ShopRepository {}\n"), ("src/b/ShopRepository.java", "class ShopRepository {}\n")],
                from: "src/Caller.java", target: "ShopRepository", imports: false,
            },
            Row {
                method: "Framework", case: "Spring controller", value: 0.85, by: "framework",
                fork: "fw/java.ts:179", rust: "r/frameworks/spring/resolve_spring_convention.rs:40",
                files: &[("build.gradle", "plugins { id 'org.springframework.boot' }\n"), ("src/Caller.java", "class Caller { void run() { new ShopController(); } }\n"), ("src/controllers/ShopController.java", "class ShopController {}\n"), ("src/a/ShopController.java", "class ShopController {}\n"), ("src/b/ShopController.java", "class ShopController {}\n")],
                from: "src/Caller.java", target: "ShopController", imports: false,
            },
            Row {
                method: "Framework", case: "Spring entity", value: 0.7, by: "framework",
                fork: "fw/java.ts:192", rust: "r/frameworks/spring/resolve_spring_convention.rs:41",
                files: &[("build.gradle", "plugins { id 'org.springframework.boot' }\n"), ("src/Caller.java", "class Caller { void run() { new Shop(); } }\n"), ("src/entities/Shop.java", "class Shop {}\n"), ("src/a/Shop.java", "class Shop {}\n"), ("src/b/Shop.java", "class Shop {}\n")],
                from: "src/Caller.java", target: "Shop", imports: false,
            },
            Row {
                method: "Framework", case: "Spring component", value: 0.8, by: "framework",
                fork: "fw/java.ts:205", rust: "r/frameworks/spring/resolve_spring_convention.rs:42",
                files: &[("build.gradle", "plugins { id 'org.springframework.boot' }\n"), ("src/Caller.java", "class Caller { void run() { new Shop2Component(); } }\n"), ("src/components/Shop2Component.java", "class Shop2Component {}\n"), ("src/a/Shop2Component.java", "class Shop2Component {}\n"), ("src/b/Shop2Component.java", "class Shop2Component {}\n")],
                from: "src/Caller.java", target: "Shop2Component", imports: false,
            },
            Row {
                method: "Framework", case: "Spring config convention", value: 0.8, by: "framework",
                fork: "fw/java.ts:205", rust: "r/frameworks/spring/resolve_spring_convention.rs:42",
                files: &[("build.gradle", "plugins { id 'org.springframework.boot' }\n"), ("src/Caller.java", "class Caller { void run() { new Shop2Config(); } }\n"), ("src/config/Shop2Config.java", "class Shop2Config {}\n"), ("src/a/Shop2Config.java", "class Shop2Config {}\n"), ("src/b/Shop2Config.java", "class Shop2Config {}\n")],
                from: "src/Caller.java", target: "Shop2Config", imports: false,
            },
            // Spring's config key with several matches, 0.75 (fw/java.ts:133), has no row here: no run reaches it. The
            // `@Value` binding node carries the key's own name (r/frameworks/spring/spring_value_bindings.rs:58-67; fork
            // java.ts:464-467), so exact-match answers it at 0.9, which outranks 0.75 (r/driver/resolve_framework_or_ordinary.rs:72-75;
            // fork index.ts:2138). r/frameworks/spring/resolve_config_key_tests.rs pins the 0.75 beside the code.
            Row {
                method: "Framework", case: "UIKit delegate", value: 0.8, by: "framework",
                fork: "fw/swift.ts:161", rust: "r/frameworks/swift/resolve_uikit.rs:49",
                files: &[("App/Caller.swift", "import UIKit\nfunc caller() { _ = PhotoDelegate.self }\n"), ("App/A/PhotoDelegate.h", "@protocol PhotoDelegate\n@end\n"), ("App/B/PhotoDelegate.h", "@protocol PhotoDelegate\n@end\n"), ("App/C/PhotoDelegate.h", "@protocol PhotoDelegate\n@end\n")],
                from: "App/Caller.swift", target: "PhotoDelegate", imports: false,
            },
        ];
        check(rows, |row| {
            // The shared store fixture's kernel extractor cannot parse these languages. Feed it their real extraction
            // and framework contributions through its indexed-node and reference inputs instead.
            let mut ctx = MemoryContext::default();
            for (path, content) in row.files {
                ctx.add_file(path, content);
            }
            let mut hand = Vec::new();
            let mut refs = Vec::new();
            let mut sources = Vec::new();
            for &(path, content) in row.files {
                if path.ends_with("/PhotoDelegate.h") {
                    let node = hand_node(NodeKind::Protocol, "PhotoDelegate", "PhotoDelegate", path, Language::Objc, 1);
                    hand.push((path, content, Language::Objc, vec![node]));
                    continue;
                }
                if path == "Sources/Cache.h" {
                    let node = hand_node(NodeKind::Class, "Cache", "Cache", path, Language::Objc, 1);
                    hand.push((path, content, Language::Objc, vec![node]));
                    continue;
                }
                let language = ::source_model::detect_language(path, Some(content), None);
                if language == Language::Objc {
                    let (name, line) = if row.case == "Swift call to Objective-C" {
                        ("fetchEntryForKey:", 2)
                    } else {
                        ("drawChart", 3)
                    };
                    let node = hand_node(NodeKind::Method, name, name, path, Language::Objc, line);
                    if row.case == "Objective-C call to Swift" {
                        refs.push(reference(&node.id, "animateWithXAxisDuration:yAxisDuration:", ReferenceKind::Edge(EdgeKind::Calls), Language::Objc, path, 4));
                    }
                    hand.push((path, content, language, vec![node]));
                    continue;
                }
                if !matches!(
                    language,
                    Language::Astro
                        | Language::Svelte
                        | Language::Vue
                        | Language::Razor
                        | Language::Properties
                        | Language::Yaml
                        | Language::Terraform
                        | Language::Cobol
                ) {
                    sources.push((path, content));
                    continue;
                }
                let found = ::extract_language::extract_language_source(path, content, language)
                    .expect("extract non-kernel source");
                for node in &found.nodes {
                    ctx.add_node(node.clone());
                }
                for mut reference in found.unresolved_references {
                    reference.file_path.get_or_insert_with(|| path.to_string());
                    reference.language.get_or_insert(language);
                    refs.push(UnresolvedRef::from_reference(&reference, &ctx));
                }
                hand.push((path, content, language, found.nodes));
            }
            let detected = FrameworkRegistry::default().detect(&ctx);
            for (path, content, language, nodes) in &mut hand {
                let found = extract_frameworks(path, content, *language, &detected);
                nodes.extend(found.nodes);
                refs.extend(found.references);
            }
            let run = store_run_with_refs(&sources, &hand, &refs);
            let index = StoreIndex {
                nodes: run.nodes,
                edges: run.edges,
                outcome: Default::default(),
            };
            edges_to(&index, row.from, row.target)
        });
    }),
];
