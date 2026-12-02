// SPDX-License-Identifier: GPL-3.0-or-later
//! Create a new hide-my-email alias via `pass-cli item alias create`.
use super::parity::sheet;
use super::*;
use proton_pass_gtk::generator::{self, RandomOptions};

/// Random, pronounceable-enough prefix: 8 lowercase letters/digits.
fn suggest_prefix() -> String {
    generator::random(&RandomOptions {
        length: 8,
        uppercase: false,
        numbers: true,
        symbols: false,
        avoid_ambiguous: true,
    })
    .map(|p| p.to_string())
    .unwrap_or_default()
}

impl Window {
    pub(super) fn alias_dialog(self: &Rc<Self>) {
        let vaults = self.vaults.borrow().clone();
        if vaults.is_empty() {
            return self.notify("Choose a vault first");
        }
        let current = self.vault.borrow().clone();
        let content = gtk::Box::new(gtk::Orientation::Vertical, 18);
        content.set_margin_top(12);
        content.set_margin_bottom(24);
        content.set_margin_start(12);
        content.set_margin_end(12);
        let group = adw::PreferencesGroup::builder()
            .description(
                "Proton creates prefix.random@domain and forwards mail to your mailbox. \
                 Proton picks the suffix, domain and mailbox; pass-cli cannot choose them.",
            )
            .build();
        let prefix = adw::EntryRow::builder()
            .title("Prefix")
            .input_purpose(gtk::InputPurpose::Email)
            .build();
        prefix.set_text(&suggest_prefix());
        let suggest = gtk::Button::builder()
            .icon_name("view-refresh-symbolic")
            .tooltip_text("Suggest a random prefix")
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .build();
        suggest.update_property(&[gtk::accessible::Property::Label("Suggest a random prefix")]);
        prefix.add_suffix(&suggest);
        group.add(&prefix);
        let names: Vec<&str> = vaults.iter().map(|v| v.name.as_str()).collect();
        let vault_row = adw::ComboRow::builder()
            .title("Vault")
            .model(&gtk::StringList::new(&names))
            .build();
        if let Some(pos) = current
            .as_ref()
            .and_then(|c| vaults.iter().position(|v| v.share_id == c.share_id))
        {
            vault_row.set_selected(pos as u32);
        }
        group.add(&vault_row);
        let preview = adw::ActionRow::builder()
            .title("Address")
            .subtitle_selectable(true)
            .build();
        preview.add_css_class("property");
        group.add(&preview);
        content.append(&group);
        let note = gtk::Label::builder()
            .label(if self.backend.mock {
                "Demo backend: the alias is fake and kept in memory only."
            } else {
                "Creates a real alias on your Proton account. Free plans include 10 aliases; \
                 Pass Plus and higher are unlimited. Delete unused aliases in Proton Pass."
            })
            .wrap(true)
            .xalign(0.0)
            .css_classes(["dim-label", "caption"])
            .build();
        content.append(&note);

        let (d, header, toasts) = sheet("New Hide-my-email Alias", &content, 440, 460);
        let create = gtk::Button::with_label("Create");
        create.add_css_class("suggested-action");
        header.pack_end(&create);

        let update = {
            let (prefix, preview, create) = (prefix.clone(), preview.clone(), create.clone());
            move || match model::alias_prefix(&prefix.text()) {
                Ok(p) => {
                    preview.set_subtitle(&format!("{p}.•••••@ (chosen by Proton)"));
                    prefix.remove_css_class("error");
                    create.set_sensitive(true);
                }
                Err(e) => {
                    preview.set_subtitle(e);
                    prefix.add_css_class("error");
                    create.set_sensitive(false);
                }
            }
        };
        update();
        let u = update.clone();
        prefix.connect_changed(move |_| u());
        let p = prefix.clone();
        suggest.connect_clicked(move |_| p.set_text(&suggest_prefix()));
        let c = create.clone();
        prefix.connect_entry_activated(move |_| {
            if c.is_sensitive() {
                c.emit_clicked();
            }
        });
        let s = Rc::downgrade(self);
        let dd = d.clone();
        let entry = prefix.clone();
        create.connect_clicked(move |b| {
            let Some(s) = s.upgrade() else { return };
            let Some(vault) = vaults.get(vault_row.selected() as usize).cloned() else {
                return;
            };
            let text = entry.text().to_string();
            b.set_sensitive(false);
            let (b, d, toasts) = (b.clone(), dd.clone(), toasts.clone());
            glib::spawn_future_local(async move {
                match s.backend.create_alias(&vault.share_id, &text).await {
                    Ok((item, address)) => {
                        d.close();
                        let toast = if address.is_empty() {
                            adw::Toast::new("Alias created")
                        } else {
                            let t = adw::Toast::new(&format!("Created {address}"));
                            t.set_button_label(Some("Copy"));
                            let w = Rc::downgrade(&s);
                            t.connect_button_clicked(move |_| {
                                if let Some(s) = w.upgrade() {
                                    s.put_clipboard(&address);
                                }
                            });
                            t
                        };
                        toast.set_timeout(8);
                        s.toast.add_toast(toast);
                        s.load_items(vault, false, Some(item));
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
        prefix.grab_focus();
    }
}
