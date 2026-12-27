//! Both stages share the same color response and directional light.
use super::{HasContext, gl, grass};

const COMMON: &str = include_str!("common.glsl");

pub(super) unsafe fn program(gl: &gl::Context, static_plants: bool) -> Result<gl::Program, String> {
    let mut vertex = include_str!("park.vert").replace("// GRASS", grass::VERTEX);
    let mut fragment = [
        COMMON,
        include_str!("sky.glsl"),
        include_str!("terrain.glsl"),
        include_str!("park.frag"),
    ]
    .concat();
    if static_plants {
        for src in [&mut vertex, &mut fragment] {
            // #version must stay first.
            src.insert_str(src.find('\n').unwrap() + 1, "#define STATIC_PLANTS\n");
        }
    }
    unsafe { link(gl, &vertex, &fragment) }
}

pub(super) unsafe fn post(gl: &gl::Context) -> Result<gl::Program, String> {
    let fragment = [COMMON, include_str!("post.frag")].concat();
    unsafe { link(gl, include_str!("post.vert"), &fragment) }
}

pub(super) unsafe fn copy(gl: &gl::Context) -> Result<gl::Program, String> {
    unsafe { link(gl, include_str!("post.vert"), include_str!("copy.frag")) }
}

/// The caller owns the current GL context for the duration of the link.
unsafe fn link(gl: &gl::Context, vertex: &str, fragment: &str) -> Result<gl::Program, String> {
    unsafe {
        let program = gl.create_program()?;
        for (stage, kind, src) in [
            ("vertex", gl::VERTEX_SHADER, vertex),
            ("fragment", gl::FRAGMENT_SHADER, fragment),
        ] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, src);
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                let log = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);
                gl.delete_program(program);
                return Err(format!(
                    "OpenGL 3.3 {stage} shader failed to compile: {log}"
                ));
            }
            gl.attach_shader(program, shader);
            gl.delete_shader(shader);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(format!("Could not link the park shaders: {log}"));
        }
        Ok(program)
    }
}
