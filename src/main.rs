use relm4::prelude::*;
use adw::prelude::*;

struct AppModel {
    counter: u8,
}

#[derive(Debug)]
enum AppInput {
    Increment,
    Decrement,
}

#[relm4::component]
impl SimpleComponent for AppModel {
    type Init = u8;
    type Input = AppInput;
    type Output = ();
    type Widgets = AppWidgets;

    view! {
        adw::Window {
            set_title: Some("Vault Hello World"),
            set_default_size: (300, 100),

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 12,
                set_margin_all: 20,

                gtk::Label {
                    #[watch]
                    set_label: &format!("Counter: {}", model.counter),
                    add_css_class: "title-1",
                },

                gtk::Button {
                    set_label: "Increment",
                    connect_clicked => AppInput::Increment,
                    add_css_class: "suggested-action",
                },

                gtk::Button {
                    set_label: "Decrement",
                    connect_clicked => AppInput::Decrement,
                    add_css_class: "destructive-action",
                },
            }
        }
    }

    fn init(
        counter: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = AppModel { counter };
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            AppInput::Increment => {
                self.counter = self.counter.wrapping_add(1);
            }
            AppInput::Decrement => {
                self.counter = self.counter.wrapping_sub(1);
            }
        }
    }
}

fn main() {
    let app = RelmApp::new("dev.villasurda.vault");
    app.run::<AppModel>(0);
}
