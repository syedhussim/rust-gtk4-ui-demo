
use gtk4::prelude::*;
use gtk4::Application;
use gtk4::ApplicationWindow;
use gtk4::Box;
use gtk4::Label;
use gtk4::Picture;
use gtk4::GestureClick;
use gtk4::Builder;
use gtk4::Align;
use gtk4::CssProvider;
use gtk4::gdk_pixbuf::Pixbuf;
use gtk4::glib::MainContext;
use gtk4::gdk;
use std::rc::Rc;
use std::cell::RefCell;

fn main() {
    
    let app = Application::builder()
        .application_id("dev.demo.app")
        .build();

    app.connect_activate(|app| {

        let provider = CssProvider::new();
        provider.load_from_path("assets/style.css");

        gtk4::style_context_add_provider_for_display(
            &gdk::Display::default().unwrap(),
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        let layout_builder = Builder::from_file("layouts/layout.xml");
        
        let window : ApplicationWindow = layout_builder.object("main_window").expect("Failed to get main_window");
        let message_list : Box = layout_builder.object("message_list").expect("Failed to get main_window");
        let details : Box = layout_builder.object("details").expect("Failed to get main_window");

        let load = async move {

            let messages = get_messages().await;

            for message in messages {
                let message_item = build_message_item(details.clone(), message);
                message_list.append(&message_item);
            }
        };

        MainContext::default().spawn_local(load);
        
        window.set_application(Some(app));
        window.show();
    });

    app.run();
}

fn build_message_item(details : Box, message : Message) -> Box {

    let rc_message = Rc::new(RefCell::new(message));
    let message_item_clone = rc_message.clone();
    let message_details_clone = rc_message.clone();

    let message_item_data = message_item_clone.borrow();

    let gesture = GestureClick::new();
    gesture.connect_pressed(move|_, _, _, _| {
        build_details(details.clone(), &message_details_clone);
    });

    let message_item = Box::new(gtk4::Orientation::Horizontal, 0);
    message_item.add_css_class("message_item");
    message_item.add_controller(gesture);

    let profile_container = Box::new(gtk4::Orientation::Horizontal, 0);
    profile_container.set_size_request(50, 50);

    let pixbuf = Pixbuf::from_file_at_scale(&message_item_data.image_path, 50, 50, true ).unwrap();
    let texture = gdk::Texture::for_pixbuf(&pixbuf);

    let profile_image: Picture =  Picture::new();
    profile_image.set_paintable(Some(&texture));
    profile_image.add_css_class("circular-image");

    profile_container.append(&profile_image);

    let content_container = Box::new(gtk4::Orientation::Vertical, 0);
    content_container.set_valign(Align::Center);
    content_container.set_width_request(280);
    content_container.set_margin_start(15);

    let email_segments = message_item_data.email.split("@").collect::<Vec<&str>>();

    let user: Label = Label::new(Some(email_segments.get(0).unwrap()));
    user.set_halign(Align::Start);
    user.add_css_class("text-style-1");

    let subject = Label::new(Some(&message_item_data.subject));
    subject.set_halign(Align::Start);
    subject.add_css_class("text-style-2");

    let date_segments = message_item_data.created_date.split(",").collect::<Vec<&str>>();

    let created_date = Label::new(Some(date_segments.get(0).unwrap()));
    created_date.set_halign(Align::End);
    created_date.set_margin_top(5);
    created_date.add_css_class("text-style-4");

    content_container.append(&user);
    content_container.append(&subject);
    content_container.append(&created_date);

    message_item.append(&profile_container);
    message_item.append(&content_container);  

    message_item   
}

fn build_details(details : Box, message_rc : &Rc<RefCell<Message>>) {

    let message = message_rc.borrow();

    let builder = Builder::from_file("layouts/details_layout.xml");
    let details_container : Box = builder.object("details_container").unwrap();

    while let Some(child) = details.last_child() {
        details.remove(&child);
    }

    let created_date : Label = builder.object("created_date").unwrap();
    created_date.set_label(&message.created_date);

    let subject : Label = builder.object("subject").unwrap();
    subject.set_label(&message.subject);

    let profile_image : Picture = builder.object("profile_image").unwrap();
    let pixbuf = Pixbuf::from_file_at_scale(&message.image_path, 50, 50, true ).unwrap();
    let texture = gdk::Texture::for_pixbuf(&pixbuf);

    profile_image.set_paintable(Some(&texture));
    profile_image.add_css_class("circular-image");

    let email_segments = message.email.split("@").collect::<Vec<&str>>();
    
    let user : Label = builder.object("user").unwrap();
    user.set_label(email_segments.get(0).unwrap());

    let email : Label = builder.object("email").unwrap();
    email.set_label(&message.email);

    let message_body : Label = builder.object("message_body").unwrap();
    message_body.set_label(&message.body);

    details.append(&details_container);
}

async fn get_messages() -> Vec<Message> {
    vec![
        Message::new("Julia@xyz.mail.demo".to_string(), "Collaboration Opportunity".to_string(), "Hey! I’ve been following your recent work and think we could team up on a project. Let me know if you're interested in discussing details.".to_string(),"images/person2.png".to_string(), "20 Nov 2025, 09:00".to_string()),
        Message::new("Ted@xyz.mail.demo".to_string(), "Request for Documentation".to_string(), "Hey, could you upload the latest API documentation? The backend team needs it before the next sprint planning session.".to_string(), "images/person1.png".to_string(), "19 Nov 2025, 12:00".to_string()),
        Message::new("Sarah@xyz.mail.demo".to_string(), "Feedback Request for Proposal Draft".to_string(), "I’ve uploaded the first draft of the proposal. When you get the chance, could you review it and send any feedback?".to_string(), "images/person4.png".to_string(), "19 Nov 2025, 14:30:00".to_string()),
        Message::new("Jonathan@xyz.mail.demo".to_string(), "Reminder: Weekly Report Due".to_string(), "Just a quick reminder that the weekly performance report is due by end of day. Let me know if you need the latest metrics.".to_string(), "images/person3.png".to_string(), "17 Nov 2025, 11:00".to_string()),
        Message::new("Priya@xyz.mail.demo".to_string(), "Client Requested a Feature Change".to_string(), "The client wants to adjust the dashboard layout. Can we discuss the feasibility during today’s sync?".to_string(), "images/person6.png".to_string(), "15 Nov 2025, 16:00".to_string()),
        Message::new("Omar@xyz.mail.demo".to_string(), "Issue With Production Logs".to_string(), "We’re missing log entries from early this morning. Could you verify whether the logging service had any downtime?".to_string(), "images/person5.png".to_string(), "14 Nov 2025, 13:00".to_string()),
        Message::new("Sarah@xyz.mail.demo".to_string(), "Onboarding Checklist Update".to_string(), "We have two new hires starting Monday. Could you update the onboarding checklist with the latest tools and procedures?".to_string(), "images/person4.png".to_string(), "13 Nov 2025, 10:00".to_string()),
    ]
}

#[derive(Debug)]
struct Message {
    email : String,
    subject : String,
    body : String,
    image_path : String,
    created_date : String
}

impl Message {
    fn new(email : String, subject : String, body : String, image_path : String, created_date : String) -> Self {
        Self {
            email, 
            subject,
            body,
            image_path,
            created_date
        }
    }
}