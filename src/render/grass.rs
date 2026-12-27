//! The 16-byte instance record holds a tuft's X, height, Z and seed.
//! Keep a separate VAO so the scene's picking and LOD ranges stay intact.
use super::{Arc, HasContext, Scene, Weak, gl};

const BLADES: i32 = 12;

pub(super) const VERTEX: &str = r"
void grassVertex() {
    // Test the whole tuft before evaluating wind and blade orientation.
    // All vertices of an instance take the same branch. Allow for lean
    // and for the vertical extent of blades at the edge of the frustum.
    vec2 root=position.xz;
    vec4 clip=view_proj*vec4(root.x,.10,root.y,1.);
    float dist=distance(eye.xz,root);
    // Include the maximum projected lean at the narrowest camera angle.
    if (dist>=12. || any(greaterThan(abs(clip.xy),vec2(clip.w+1.85)))) {
        gl_Position=vec4(0.,0.,2.,1.);
        return;
    }
    float blade=float(gl_VertexID / 3);
    int corner=gl_VertexID % 3;
    float tip=corner==2 ? 1. : 0.;
    float seed=rgb.x;
    float rand=fract(seed*17.53+blade*.618);
    float angle=6.283185*seed+blade*2.39996;
    vec2 side=vec2(cos(angle),sin(angle));
    vec2 across=vec2(-side.y,side.x);
    // Collapse distant blades into the turf before crossing a cell boundary.
    // Vary the transition to avoid a visible ring in front of the viewer.
    float fade=1.-smoothstep(5.+rand*2.,12.,dist);
    float height=position.y*(.54+.53*rand)*fade;
    float wave=sin(dot(root,vec2(1.7,-.8))-2.3*breeze);
    float gust=sin(dot(root,vec2(.52,.31))-1.3*breeze);
    vec2 bend=vec2(.26,.09)*(.7+gust+.45*wave);
    vec2 xz=root+side*(.012+.061*fract(rand*7.37));
    xz+=tip*height*(side*(.64-.42*rand)+bend);
    xz+=across*((corner==0 ? -1. : 1.)*(1.-tip)*(.005+.004*rand)*fade);
    vec3 world=vec3(xz.x,tip*height,xz.y);
    vec3 base=season==3 ? vec3(.43,.55,.37) :
              season==2 ? vec3(.58,.52,.25) :
              season==1 ? vec3(.59,.62,.27) : vec3(.46,.61,.23);
    vec3 gold=vec3(.89,.80,.44);
    if (ground_cover==1) base=base*vec3(.78,.89,.86);
    base=mix(base,gold,smoothstep(.72,1.,seed)*(season==1 ? .57 : .25));
    color=base*(.92+.11*rand+.33*tip)+tip*vec3(.055,.042,.024);
    plant=1.;
    vertex_world=world;
    vertex_shadow=(light*vec4(world,1.)).xyz*.5+.5;
    gl_Position=view_proj*vec4(world,1.);
}
";

pub(super) struct Grass {
    vao: gl::VertexArray,
    vbo: gl::Buffer,
    source: Weak<Vec<[f32; 4]>>,
}

impl Grass {
    pub(super) unsafe fn new(gl: &gl::Context) -> Result<Self, String> {
        unsafe {
            let vao = gl.create_vertex_array()?;
            let vbo = gl
                .create_buffer()
                .inspect_err(|_| gl.delete_vertex_array(vao))?;
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(gl::ARRAY_BUFFER, Some(vbo));
            for (slot, size, offset) in [(0, 3, 0), (1, 1, 12)] {
                gl.enable_vertex_attrib_array(slot);
                gl.vertex_attrib_pointer_f32(slot, size, gl::FLOAT, false, 16, offset);
                gl.vertex_attrib_divisor(slot, 1);
            }
            Ok(Self {
                vao,
                vbo,
                source: Weak::new(),
            })
        }
    }

    pub(super) unsafe fn destroy(self, gl: &gl::Context) {
        unsafe {
            gl.delete_vertex_array(self.vao);
            gl.delete_buffer(self.vbo);
        }
    }

    pub(super) unsafe fn draw(&mut self, gl: &gl::Context, scene: &Scene) -> usize {
        if scene.grass.is_empty() {
            return 0;
        }
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            let source = Arc::downgrade(&scene.grass);
            if !self.source.ptr_eq(&source) {
                gl.bind_buffer(gl::ARRAY_BUFFER, Some(self.vbo));
                gl.buffer_data_u8_slice(
                    gl::ARRAY_BUFFER,
                    bytemuck::cast_slice(&scene.grass),
                    gl::STATIC_DRAW,
                );
                self.source = source;
            }
            gl.draw_arrays_instanced(gl::TRIANGLES, 0, 3 * BLADES, scene.grass.len() as i32);
        }
        scene.grass.len() * (3 * BLADES) as usize
    }
}
