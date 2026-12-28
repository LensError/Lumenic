#![forbid(unsafe_code)]

use accesskit::{
    Action, ActionRequest, Node, NodeId, Rect as AkRect, Role as AkRole, Toggled, TreeId, TreeInfo,
    TreeUpdate,
};
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

use crate::os::UserEvent;
use crate::ui::draw::{Role, SemanticNode};
use crate::ui::types::PointerButton;
use crate::ui::UiContext;

const ROOT_NODE_ID: NodeId = NodeId(1);

fn widget_to_ak_id(raw: u64) -> NodeId {
    // Reserve NodeId(0) (invalid) and NodeId(1) (window root).
    let id = raw.wrapping_add(2);
    if id <= 1 {
        NodeId(id.wrapping_add(2))
    } else {
        NodeId(id)
    }
}

fn map_role(role: Role) -> AkRole {
    match role {
        Role::Window => AkRole::Window,
        Role::Container => AkRole::GenericContainer,
        Role::Button => AkRole::Button,
        Role::Toggle => AkRole::Switch,
        Role::Checkbox => AkRole::CheckBox,
        Role::Radio => AkRole::RadioButton,
        Role::Slider => AkRole::Slider,
        Role::TextInput => AkRole::TextInput,
        Role::Dropdown => AkRole::ComboBox,
        Role::Modal => AkRole::Dialog,
        Role::TabList => AkRole::TabList,
        Role::Tab => AkRole::Tab,
        Role::Tree => AkRole::Tree,
        Role::TreeItem => AkRole::TreeItem,
        Role::Menu => AkRole::Menu,
        Role::MenuItem => AkRole::MenuItem,
        Role::Tooltip => AkRole::Tooltip,
        Role::ProgressBar => AkRole::ProgressIndicator,
        Role::ScrollArea => AkRole::ScrollView,
        Role::SplitDivider | Role::Divider => AkRole::Splitter,
        Role::Label => AkRole::Label,
        Role::Image => AkRole::Image,
        Role::Viewport => AkRole::Canvas,
    }
}

pub(crate) struct A11yBridge {
    adapter: accesskit_winit::Adapter,
}

impl A11yBridge {
    pub(crate) fn new(
        event_loop: &ActiveEventLoop,
        window: &Window,
        proxy: winit::event_loop::EventLoopProxy<UserEvent>,
    ) -> Self {
        let adapter = accesskit_winit::Adapter::with_event_loop_proxy(event_loop, window, proxy);
        Self { adapter }
    }

    pub(crate) fn process_event(&mut self, window: &Window, event: &winit::event::WindowEvent) {
        self.adapter.process_event(window, event);
    }

    pub(crate) fn update(&mut self, title: &str, scale_factor: f64, semantics: &[SemanticNode]) {
        self.adapter
            .update_if_active(|| build_tree_update(title, scale_factor, semantics));
    }
}

pub(crate) fn build_tree_update(
    title: &str,
    scale_factor: f64,
    semantics: &[SemanticNode],
) -> TreeUpdate {
    let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    };
    let mut nodes: Vec<(NodeId, Node)> = Vec::with_capacity(semantics.len() + 1);
    let mut child_ids: Vec<NodeId> = Vec::with_capacity(semantics.len());
    let mut focus = ROOT_NODE_ID;

    for sem in semantics {
        let ak_id = widget_to_ak_id(sem.id.0);
        if child_ids.contains(&ak_id) {
            continue;
        }
        let mut node = Node::new(map_role(sem.role));
        if !sem.label.is_empty() {
            node.set_label(sem.label.clone());
        }
        if let Some(ref val) = sem.value {
            match sem.role {
                Role::Toggle | Role::Checkbox | Role::Radio => {
                    let t = match val.as_str() {
                        "true" => Toggled::True,
                        "mixed" => Toggled::Mixed,
                        _ => Toggled::False,
                    };
                    node.set_toggled(t);
                }
                _ => {
                    node.set_value(val.clone());
                }
            }
        }
        node.set_bounds(AkRect {
            x0: f64::from(sem.bounds.x) * scale,
            y0: f64::from(sem.bounds.y) * scale,
            x1: f64::from(sem.bounds.x + sem.bounds.w) * scale,
            y1: f64::from(sem.bounds.y + sem.bounds.h) * scale,
        });
        if !sem.enabled {
            node.set_disabled();
        }
        if sem.focusable && sem.enabled {
            node.add_action(Action::Focus);
            if matches!(
                sem.role,
                Role::Button
                    | Role::Toggle
                    | Role::Checkbox
                    | Role::Radio
                    | Role::Tab
                    | Role::MenuItem
                    | Role::TreeItem
                    | Role::Dropdown
            ) {
                node.add_action(Action::Click);
            }
        }
        if sem.focused {
            focus = ak_id;
        }
        child_ids.push(ak_id);
        nodes.push((ak_id, node));
    }

    let mut root = Node::new(AkRole::Window);
    if !title.is_empty() {
        root.set_label(title.to_owned());
    }
    root.set_children(child_ids);
    nodes.insert(0, (ROOT_NODE_ID, root));

    TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(ROOT_NODE_ID)),
        tree_id: TreeId::ROOT,
        focus,
    }
}

pub(crate) fn dispatch_action(ui: &mut UiContext, req: &ActionRequest) -> bool {
    let target = ui
        .semantics()
        .iter()
        .find(|s| widget_to_ak_id(s.id.0) == req.target_node)
        .cloned();
    let Some(sem) = target else {
        return false;
    };
    match req.action {
        Action::Click => {
            let cx = sem.bounds.x + sem.bounds.w * 0.5;
            let cy = sem.bounds.y + sem.bounds.h * 0.5;
            ui.on_pointer_move(cx, cy);
            ui.on_pointer_down(PointerButton::Left);
            ui.on_pointer_up(PointerButton::Left);
            true
        }
        Action::Focus => {
            ui.set_focus(Some(sem.id));
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{build_tree_update, dispatch_action, widget_to_ak_id, ROOT_NODE_ID};
    use crate::ui::UiContext;
    use accesskit::{Action, ActionRequest, Role as AkRole, TreeId};

    #[test]
    fn a11y_tree_update_and_click_action_dispatch() {
        let mut ui = UiContext::new();
        let mut clicks = 0u32;
        let run = |ui: &mut UiContext, clicks: &mut u32| {
            ui.begin_frame(300.0, 200.0, 2.0);
            if ui.btn("Submit").clicked() {
                *clicks += 1;
            }
            ui.end_frame();
        };
        run(&mut ui, &mut clicks);
        let update = build_tree_update("Test Window", 2.0, ui.semantics());
        assert_eq!(update.tree.as_ref().unwrap().root, ROOT_NODE_ID);
        let btn_sem = ui.semantics().iter().find(|s| s.label == "Submit").unwrap();
        let ak_id = widget_to_ak_id(btn_sem.id.0);
        let btn_node = update.nodes.iter().find(|(id, _)| *id == ak_id).unwrap();
        assert_eq!(btn_node.1.role(), AkRole::Button);

        let req = ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: ak_id,
            data: None,
        };
        assert!(dispatch_action(&mut ui, &req));
        run(&mut ui, &mut clicks);
        assert_eq!(clicks, 1);
    }
}
