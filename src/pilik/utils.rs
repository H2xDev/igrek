pub async fn show_shader_errors(shader_module: &wgpu::ShaderModule) {
    let info = shader_module.get_compilation_info().await;

    if info.messages.len() == 0 {
        println!("Shader compiled successfully with no messages.");
    }

    for message in info.messages {
        let valid_message = message.message.replace("\\n", "\n");
        eprintln!("\n=========================Shader compilation message=========================\n");
        eprintln!("{}", valid_message);
    }

    eprintln!("\n=========================End of shader compilation messages=========================\n");
}
