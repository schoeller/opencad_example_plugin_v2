//! API v2 example plugin.
//!
//! Reports `api_version = 2` and implements only the v2 plugin surface.
//! It is built against the host's current `acadrust` revision so it can be
//! used to verify that API v2 plugins still load correctly when the acadrust
//! gate is restricted to API v4+.

use ocs_plugin_api::host::{BuiltinPlugin, HostApi};
use ocs_plugin_api::manifest::{ApiVersion, PluginManifest};
use ocs_plugin_api::ribbon::{CadModule, IconKind, ModuleEvent, RibbonGroup, RibbonItem, ToolDef};

static MANIFEST: PluginManifest = PluginManifest {
    id: "opencad.example_v2",
    name: "Example Plugin V2",
    version: env!("CARGO_PKG_VERSION"),
    description: "API v2 example plugin for acadrust gate testing.",
    api_version: ApiVersion { major: 2 },
    ribbon_order: 90,
    xdata_apps: &[],
    command_prefixes: &["EXV2_"],
};

struct ExampleModule;

impl CadModule for ExampleModule {
    fn id(&self) -> &'static str {
        "example_v2"
    }
    fn title(&self) -> &'static str {
        "Example V2"
    }
    fn ribbon_groups(&self) -> &[RibbonGroup] {
        static GROUPS: std::sync::OnceLock<Vec<RibbonGroup>> = std::sync::OnceLock::new();
        GROUPS.get_or_init(|| {
            vec![RibbonGroup {
                title: "Test",
                tools: vec![RibbonItem::LargeTool(ToolDef {
                    id: "EXV2_HELLO",
                    label: "Hello V2",
                    icon: IconKind::Glyph("V2"),
                    event: ModuleEvent::Command("EXV2_HELLO".to_string()),
                })],
            }]
        })
    }
}

struct ExamplePlugin;

impl BuiltinPlugin for ExamplePlugin {
    fn manifest(&self) -> &'static PluginManifest {
        &MANIFEST
    }
    fn ribbon(&self) -> Box<dyn CadModule> {
        Box::new(ExampleModule)
    }
    fn dispatch(&self, host: &mut dyn HostApi, cmd: &str) -> bool {
        match cmd {
            "EXV2_HELLO" => {
                host.push_info("Hello from API v2 example plugin");
                true
            }
            _ => false,
        }
    }
}

#[no_mangle]
pub extern "C" fn ocs_plugin_api_version() -> u32 {
    2
}

#[no_mangle]
pub extern "C" fn ocs_plugin_register() -> *mut Box<dyn BuiltinPlugin> {
    let plugin: Box<dyn BuiltinPlugin> = Box::new(ExamplePlugin);
    Box::into_raw(Box::new(plugin))
}
