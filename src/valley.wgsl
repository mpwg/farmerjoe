struct View { center: vec2f, size: vec2f }
@group(0) @binding(0) var<uniform> camera: View;
struct V {
 @builtin(position) pos: vec4f,
 @location(0) color: vec3f,
 @location(1) uv: vec2f,
 @location(2) world: vec3f,
 @location(3) normal: vec3f,
 @location(4) @interpolate(flat) flag: f32,
}
@vertex fn vs(@location(0) p:vec3f,@location(1) n:vec3f,
 @location(2) x:vec4f, @location(3) y:vec4f,@location(4) z:vec4f,@location(5) color:vec4f)->V{
 var v:V;
 let model=mat3x3f(x.xyz,y.xyz,z.xyz);
 var off=p;
 var norm=n;
 if(color.w>=1.0){
    let ratio=color.w-1.0;
    off=vec3f(p.x*mix(1.0,ratio,p.y),p.y,p.z*mix(1.0,ratio,p.y));
    if(n.y==0.){norm.y=(1.0-ratio)*dot(x.xyz,x.xyz)/dot(y.xyz,y.xyz);}
 }
 let wp=model*off+vec3f(x.w,y.w,z.w);
 let q=wp-vec3f(camera.center.x,0,camera.center.y);
 v.world=wp;v.uv=p.xz*2.0;
 v.normal=normalize(model*norm);
 v.color=color.xyz;v.flag=color.w;
 v.pos=vec4f(q.x*2.0/camera.size.x,(q.y*0.7332121-q.z*0.68)*2.0/camera.size.y,
    0.5-(q.y*0.68+q.z*0.7332121)*0.012,1.);
 return v;
}
fn hash(p:vec2f)->f32{
 let a=fract(vec3f(p.xyx)*vec3f(0.1031,0.1030,0.0973));
 let b=a+dot(a,a.yzx+33.33);
 return fract((b.x+b.y)*b.z);
}
fn value(p:vec2f)->f32 {
 let f=fract(p);let i=floor(p);
 let t=f*f*(3.0-2.0*f);
 return mix(mix(hash(i),hash(i+vec2f(1,0)),t.x),mix(hash(i+vec2f(0,1)),hash(i+vec2f(1,1)),t.x),t.y);
}
@fragment fn fs(v:V)->@location(0) vec4f{
 if(v.flag== -1.0){
   return vec4f(v.color,0.34*(1.0-smoothstep(0.23,1.0,dot(v.uv,v.uv))));
 }
 var n=normalize(v.normal);
 if(v.flag== -2. && n.z+n.y<0.){n= -n;}
 let light=normalize(vec3f(-0.55,0.82,0.36));
 let sun=clamp(dot(n,light)*0.66+0.36,0.,1.);
 var lit=v.color*mix(vec3f(0.64,0.64,0.75),vec3f(1.095,1.055,0.98),sun);
 lit+=sun*sun*vec3f(0.035,0.028,0.017);
 let p=v.world;
 if(p.y<0.035){
    let pattern=value(p.xz*0.8)*0.125+value(p.xz*4.5)*0.047-0.09;
    lit+=pattern*vec3f(1.0,0.8,0.5);
 }
 let edge=1.0-max(0.,dot(n,vec3f(0.,0.68,0.7332121)));
 lit+=vec3f(0.062,0.05,0.028)*edge*edge*sun;
 return vec4f(lit,1.);
}
