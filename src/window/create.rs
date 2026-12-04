// SPDX-License-Identifier: GPL-3.0-or-later
//! The Create item menu, matching the official Proton Pass choice of types,
//! plus a new-folder dialog.
use super::parity::sheet;
use super::*;

/// One row in the Create item menu or the Other submenu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CreateEntry {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    pub css: &'static str,
    pub kind: Option<&'static str>,
}

pub(super) const CREATE_MENU: &[CreateEntry] = &[
    CreateEntry {
        id: "login",
        label: "Login",
        icon: "avatar-default-symbolic",
        css: "ppg-type-login",
        kind: Some("login"),
    },
    CreateEntry {
        id: "alias",
        label: "Alias",
        icon: "mail-unread-symbolic",
        css: "ppg-type-alias",
        kind: None,
    },
    CreateEntry {
        id: "card",
        label: "Card",
        icon: "auth-smartcard-symbolic",
        css: "ppg-type-card",
        kind: Some("creditcard"),
    },
    CreateEntry {
        id: "note",
        label: "Note",
        icon: "text-x-generic-symbolic",
        css: "ppg-type-note",
        kind: Some("note"),
    },
    CreateEntry {
        id: "identity",
        label: "Identity",
        icon: "contact-new-symbolic",
        css: "ppg-type-identity",
        kind: Some("identity"),
    },
    CreateEntry {
        id: "other",
        label: "Other",
        icon: "preferences-system-symbolic",
        css: "ppg-type-other",
        kind: None,
    },
    CreateEntry {
        id: "password",
        label: "Password",
        icon: "dialog-password-symbolic",
        css: "ppg-type-password",
        kind: None,
    },
    CreateEntry {
        id: "folder",
        label: "Folder",
        icon: "folder-new-symbolic",
        css: "ppg-type-folder",
        kind: None,
    },
];

/// Types that the official app hides behind Other. Wi-Fi and SSH key stay
/// reachable here, together with custom items.
pub(super) const OTHER_MENU: &[CreateEntry] = &[
    CreateEntry {
        id: "custom",
        label: "Custom item",
        icon: "text-x-generic-symbolic",
        css: "ppg-type-custom",
        kind: Some("custom"),
    },
    CreateEntry {
        id: "wifi",
        label: "Wi-Fi",
        icon: "network-wireless-symbolic",
        css: "ppg-type-wifi",
        kind: Some("wifi"),
    },
    CreateEntry {
        id: "sshkey",
        label: "SSH key",
        icon: "utilities-terminal-symbolic",
        css: "ppg-type-sshkey",
        kind: Some("sshkey"),
    },
];

pub(super) fn type_badge(icon: &str, css: &str) -> gtk::Overlay {
    // Fixed square, no padding: the 16px glyph is centered in the 28px circle.
    // (CSS padding plus GtkBox start-packing previously sat icons up and left.)
    let badge = gtk::Overlay::new();
    badge.set_halign(gtk::Align::Center);
    badge.set_valign(gtk::Align::Center);
    badge.set_hexpand(false);
    badge.set_vexpand(false);
    badge.set_size_request(28, 28);
    badge.set_overflow(gtk::Overflow::Hidden);
    badge.add_css_class("ppg-type-badge");
    badge.add_css_class(css);
    let image = gtk::Image::from_icon_name(icon);
    image.set_pixel_size(16);
    image.set_halign(gtk::Align::Center);
    image.set_valign(gtk::Align::Center);
    image.set_hexpand(false);
    image.set_vexpand(false);
    badge.add_overlay(&image);
    badge
}

fn menu_row(entry: &CreateEntry, disclose: bool) -> adw::ActionRow {
    let r = adw::ActionRow::builder()
        .title(entry.label)
        .activatable(true)
        .build();
    r.add_prefix(&type_badge(entry.icon, entry.css));
    if disclose {
        let arrow = gtk::Image::from_icon_name("go-next-symbolic");
        arrow.add_css_class("dim-label");
        r.add_suffix(&arrow);
    }
    r.update_property(&[gtk::accessible::Property::Label(entry.label)]);
    r.set_widget_name(entry.id);
    r
}

fn create_menu_list(entries: &[CreateEntry], disclose_other: bool) -> gtk::ListBox {
    let list = gtk::ListBox::new();
    list.set_selection_mode(gtk::SelectionMode::None);
    list.add_css_class("ppg-create-menu");
    for entry in entries {
        list.append(&menu_row(entry, disclose_other && entry.id == "other"));
    }
    list
}

pub(super) fn load_css() {
    const CSS: &str = include_str!("../../data/style.css");
    let provider = gtk::CssProvider::new();
    provider.load_from_string(CSS);
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

impl Window {
    pub(super) fn attach_create_menu(self: &Rc<Self>) {
        let stack = &self.create_stack;
        stack.set_vhomogeneous(false);
        stack.set_hhomogeneous(true);
        stack.set_transition_type(gtk::StackTransitionType::SlideLeftRight);

        let main = create_menu_list(CREATE_MENU, true);

        let other_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
        other_box.add_css_class("ppg-create-menu");
        let back = gtk::Button::builder()
            .css_classes(["flat"])
            .halign(gtk::Align::Start)
            .margin_start(4)
            .margin_end(4)
            .margin_top(2)
            .margin_bottom(2)
            .child(
                &adw::ButtonContent::builder()
                    .icon_name("go-previous-symbolic")
                    .label("Create item")
                    .build(),
            )
            .build();
        back.update_property(&[gtk::accessible::Property::Label("Back to Create item")]);
        let other = create_menu_list(OTHER_MENU, false);
        other_box.append(&back);
        other_box.append(&other);

        stack.add_named(&main, Some("main"));
        stack.add_named(&other_box, Some("other"));
        stack.set_visible_child_name("main");

        let popover = gtk::Popover::new();
        popover.set_child(Some(stack));
        popover.set_has_arrow(true);
        popover.set_autohide(true);

        let s = Rc::downgrade(self);
        let stack_w = stack.clone();
        let popover_w = popover.clone();
        main.connect_row_activated(move |_, row| {
            let Some(s) = s.upgrade() else { return };
            s.activate_create_entry(row.widget_name().as_str(), &stack_w, &popover_w);
        });
        let s = Rc::downgrade(self);
        let stack_w = stack.clone();
        let popover_w = popover.clone();
        other.connect_row_activated(move |_, row| {
            let Some(s) = s.upgrade() else { return };
            s.activate_create_entry(row.widget_name().as_str(), &stack_w, &popover_w);
        });
        let stack_w = stack.clone();
        back.connect_clicked(move |_| {
            stack_w.set_visible_child_name("main");
        });
        let stack_w = stack.clone();
        popover.connect_closed(move |_| {
            stack_w.set_visible_child_name("main");
        });
        self.new_button.set_popover(Some(&popover));
    }

    fn activate_create_entry(
        self: &Rc<Self>,
        id: &str,
        stack: &gtk::Stack,
        popover: &gtk::Popover,
    ) {
        match id {
            "other" => stack.set_visible_child_name("other"),
            "alias" => {
                popover.popdown();
                self.alias_dialog();
            }
            "password" => {
                popover.popdown();
                self.generator_dialog(None);
            }
            "folder" => {
                popover.popdown();
                self.folder_dialog();
            }
            id => {
                if let Some(kind) = CREATE_MENU
                    .iter()
                    .chain(OTHER_MENU.iter())
                    .find(|e| e.id == id)
                    .and_then(|e| e.kind)
                {
                    popover.popdown();
                    self.item_editor(kind, None);
                }
            }
        }
    }

    #[cfg(test)]
    pub(super) fn popup_create_menu(&self, other: bool) {
        self.create_stack
            .set_visible_child_name(if other { "other" } else { "main" });
        self.new_button.popup();
    }
    /// A dialog that shows the same rows as the popover, used for screenshots
    /// because GTK popovers live on a separate surface and are not captured
    /// with the window.
    pub(super) fn show_create_menu_capture(self: &Rc<Self>, other: bool) {
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        if other {
            let back = gtk::Button::builder()
                .css_classes(["flat"])
                .halign(gtk::Align::Start)
                .margin_start(4)
                .margin_top(2)
                .child(
                    &adw::ButtonContent::builder()
                        .icon_name("go-previous-symbolic")
                        .label("Create item")
                        .build(),
                )
                .build();
            content.append(&back);
            content.append(&create_menu_list(OTHER_MENU, false));
        } else {
            content.append(&create_menu_list(CREATE_MENU, true));
        }
        let title = if other { "Other" } else { "Create item" };
        let (d, _, _) = sheet(title, &content, 300, if other { 360 } else { 620 });
        self.track_dialog(&d);
        d.present(Some(&self.win));
    }

    #[cfg(test)]
    pub(super) fn create_menu_labels(&self) -> Vec<String> {
        let child = self.create_stack.visible_child().unwrap();
        let list = if self.create_stack.visible_child_name().as_deref() == Some("other") {
            child.last_child()
        } else {
            Some(child)
        };
        let Some(list) = list.and_downcast::<gtk::ListBox>() else {
            return vec![];
        };
        let mut labels = vec![];
        let mut i = 0;
        while let Some(row) = list.row_at_index(i) {
            if let Some(r) = row.downcast_ref::<adw::ActionRow>() {
                labels.push(r.title().to_string());
            }
            i += 1;
        }
        labels
    }

    /// New folder: mock always, real accounts only with `PPG_ENABLE_REAL_EDITS`.
    pub(super) fn folder_dialog(self: &Rc<Self>) {
        if !self.backend.can_edit() {
            return self.notify(backend::ERR_EDITING_DISABLED);
        }
        let Some(vault) = self.vault.borrow().clone() else {
            return self.notify("Choose a vault first");
        };
        let folders = self.folders.borrow().clone();
        let content = gtk::Box::new(gtk::Orientation::Vertical, 18);
        content.set_margin_top(12);
        content.set_margin_bottom(24);
        content.set_margin_start(12);
        content.set_margin_end(12);
        let group = adw::PreferencesGroup::builder()
            .description(if self.backend.mock {
                "Demo backend: the folder is kept in memory only."
            } else {
                "Folders group items inside a vault. Nested folders are allowed."
            })
            .build();
        let name = adw::EntryRow::builder().title("Name").build();
        group.add(&name);
        let mut parent_ids = vec![String::new()];
        let mut parent_names = vec!["Vault root".to_string()];
        let mut sorted = folders.clone();
        model::sort_folders(&mut sorted);
        for f in &sorted {
            parent_ids.push(f.id.clone());
            let depth = model::folder_depth(&sorted, &f.id);
            let prefix = "— ".repeat(depth);
            parent_names.push(format!("{prefix}{}", f.name));
        }
        let names: Vec<&str> = parent_names.iter().map(String::as_str).collect();
        let parent = adw::ComboRow::builder()
            .title("Inside")
            .model(&gtk::StringList::new(&names))
            .build();
        if let Some(cur) = self.folder.borrow().as_ref() {
            if let Some(i) = parent_ids.iter().position(|id| id == &cur.id) {
                parent.set_selected(i as u32);
            }
        }
        group.add(&parent);
        content.append(&group);

        let (d, header, toasts) = sheet("New Folder", &content, 420, 360);
        let create = gtk::Button::with_label("Create");
        create.add_css_class("suggested-action");
        create.set_sensitive(false);
        header.pack_end(&create);
        let c = create.clone();
        name.connect_changed(move |e| {
            c.set_sensitive(!e.text().trim().is_empty());
        });
        let c = create.clone();
        name.connect_entry_activated(move |_| {
            if c.is_sensitive() {
                c.emit_clicked();
            }
        });
        let s = Rc::downgrade(self);
        let dd = d.clone();
        let name_entry = name.clone();
        create.connect_clicked(move |b| {
            let Some(s) = s.upgrade() else { return };
            let text = name_entry.text().to_string();
            let parent_id = parent_ids
                .get(parent.selected() as usize)
                .cloned()
                .filter(|id| !id.is_empty());
            b.set_sensitive(false);
            let (b, d, toasts, vault) = (b.clone(), dd.clone(), toasts.clone(), vault.clone());
            glib::spawn_future_local(async move {
                match s
                    .backend
                    .create_folder(&vault.share_id, &text, parent_id.as_deref())
                    .await
                {
                    Ok(folder) => {
                        d.close();
                        s.notify(&format!("Created “{}”", folder.name));
                        s.folders.borrow_mut().push(folder.clone());
                        s.select_folder(Some(folder));
                    }
                    Err(e) => {
                        b.set_sensitive(true);
                        toasts.add_toast(adw::Toast::new(e));
                    }
                }
            });
        });
        self.track_dialog(&d);
        d.present(Some(&self.win));
        name.grab_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_order() {
        assert_eq!(
            CREATE_MENU.iter().map(|e| e.label).collect::<Vec<_>>(),
            [
                "Login", "Alias", "Card", "Note", "Identity", "Other", "Password", "Folder"
            ]
        );
        assert_eq!(
            OTHER_MENU.iter().map(|e| e.label).collect::<Vec<_>>(),
            ["Custom item", "Wi-Fi", "SSH key"]
        );
        assert_eq!(CREATE_MENU.len(), 8);
    }
}
