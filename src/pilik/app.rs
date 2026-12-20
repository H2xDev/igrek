use winit::application::ApplicationHandler;
use std::sync::Arc;
use winit::event::{ WindowEvent };
use winit::event_loop::{ ActiveEventLoop, EventLoop, ControlFlow };
use winit::window::{ Window, WindowId };
use crate::pilik::main_render::MainRender;

use super::context::Context;

#[derive(Default)]
pub struct App {
    pub window: Option<Arc<Window>>,
    pub context: Option<Context>,
    pub main_render: Option<MainRender>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.window = Some(Arc::new(event_loop.create_window(Window::default_attributes()).unwrap()));
        self.context = Some(pollster::block_on(Context::new(self.window.clone().unwrap())));


        let main_render_instance = MainRender::new(
            self.context.as_ref().unwrap().device.clone(),
            self.context.as_ref().unwrap().queue.clone()
        );

        self.main_render = Some(main_render_instance);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            },
            WindowEvent::RedrawRequested => {
                self.window.as_ref().unwrap().request_redraw();

                let Some(frame) = self.context.as_mut()
                    .expect("Context should be initialized before rendering")
                    .get_screen_texture() else {
                        return;
                    };

                let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
                let context = self.context.as_mut().expect("Context should be initialized before rendering");
                
                context.render(&view)
                    .expect("Rendering failed");

                self.main_render.as_mut()
                    .expect("MainRender should be initialized before rendering")
                    .render(&view);

                context.queue.present(frame);
            },
            _ => (),
        }
    }
}

impl App {
    pub fn new() -> App {
        let event_loop = EventLoop::new().unwrap();
        event_loop.set_control_flow(ControlFlow::Poll);
        event_loop.set_control_flow(ControlFlow::Wait);

        let mut app = App::default();
        let result = event_loop.run_app(&mut app);

        match result {
            Ok(_) => println!("Application exited successfully."),
            Err(e) => eprintln!("Application exited with error: {:?}", e),
        }

        return app;
    }
}
