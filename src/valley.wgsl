struct View { center: vec2f, size: vec2f, axis: vec4f, light: vec4f, river: vec4f, pool: vec4f, roads: array<vec4f,5>, radii: vec4f, last: vec4f }
@group(0) @binding(0) var<uniform> camera: View;
@group(0) @binding(1) var shadow_map:texture_2d<f32>;
@group(0) @binding(2) var filtering:sampler;
fn span()->f32{return length(vec2f(camera.size.x,camera.size.y/camera.axis.z));}
@vertex fn project_light(@location(0) p:vec3f,@location(2) x:vec4f,
 @location(3) y:vec4f,@location(4) z:vec4f,@location(5) color:vec4f)->@builtin(position) vec4f{
 var q=p;
 if(color.w>=1.){let radius=mix(1.,color.w-1.,p.y);q=vec3f(p.x*radius,p.y,p.z*radius);}
 let pos=mat3x3f(x.xyz,y.xyz,z.xyz)*q+vec3f(x.w,y.w,z.w);
 let planar=pos.xz-camera.center-pos.y*camera.light.xz/camera.light.y;
 return vec4f(planar*vec2f(2.,-2.)/span(),0.,1.);
}
@fragment fn mask()->@location(0) vec4f{return vec4f(1.);}
fn shading(p:vec2f)->vec3f{
 if(camera.light.w<=0.){return vec3f(1.);}
 let at=(p-camera.center)/span()+0.5;
 let d=vec2f(0.7)/vec2f(textureDimensions(shadow_map));
 let r=vec2f(d.x,-d.y);
 let cover=(textureSampleLevel(shadow_map,filtering,at+d,0.).x+
            textureSampleLevel(shadow_map,filtering,at-d,0.).x+
            textureSampleLevel(shadow_map,filtering,at+r,0.).x+
            textureSampleLevel(shadow_map,filtering,at-r,0.).x)*0.25;
 return vec3f(1.)-cover*camera.light.w*vec3f(1.,0.88,0.42);
}
struct V {
 @builtin(position) pos: vec4f,
 @location(0) color: vec3f,
 @location(1) uv: vec2f,
 @location(2) world: vec3f,
 @location(3) normal: vec3f,
 @location(4) @interpolate(flat) flag: f32,
 @location(5) @interpolate(flat) half_face: vec2f,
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
    if(n.y==0.){norm.y=1.0-ratio;}
 }
 let wp=model*off+vec3f(x.w,y.w,z.w);
 let q=wp-vec3f(camera.center.x,0,camera.center.y);
 v.world=wp;v.uv=p.xz*2.0;
 let squares=vec3f(dot(x.xyz,x.xyz),dot(y.xyz,y.xyz),dot(z.xyz,z.xyz));
 v.half_face=vec2f(0.);
 if(color.w== -4.){
    let extent=sqrt(squares)*0.5;
    // Measure distances to the four edges in local metres, even on a
    // turning windmill sail. The longest dimension follows the grain.
    let side=abs(n.x)>0.9;
    let top=abs(n.y)>0.9;
    let face=select(select(p.xy,p.zy,side),p.xz,top);
    let size=select(select(extent.xy,extent.zy,side),extent.xz,top);
    v.half_face=select(size,size.yx,size.y>size.x);
    v.uv=select(face,face.yx,size.y>size.x)*2.;
 }
 v.normal=normalize(model*(norm/max(vec3f(0.00000001),squares)));
 v.color=color.xyz;v.flag=color.w;
 let right=camera.axis.xy;
 let dist=dot(q.xz,vec2f(-right.y,right.x));
 v.pos=vec4f(dot(q.xz,right)*2.0/camera.size.x,(q.y*camera.axis.w-dist*camera.axis.z)*2.0/camera.size.y,
    0.5-(q.y*camera.axis.z+dist*camera.axis.w)*0.0105,1.);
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
fn trail(p:vec2f,a:vec2f,b:vec2f,width:f32)->f32{
 let d=b-a;
 return length(p-a-d*clamp(dot(p-a,d)/dot(d,d),0.,1.))-width;
}
fn terrain(p:vec2f)->vec3f{
 let variation=value(p*0.78);
 let speckle=value(p*5.2);
 let width=camera.river.w+smoothstep(0.,1.,1.-abs(p.y-camera.pool.x)*camera.pool.y)*camera.pool.z;
 let margin=abs(p.x-camera.river.x-camera.river.y*sin(p.y*camera.river.z))-width+0.12*(variation-0.5)+max(0.,camera.pool.w-p.y)*1.5;
 if(margin<0.){
    let time=camera.last.y;
    let flow=p*vec2f(2.4,4.7)-vec2f(0.,time*0.84);
    let waves=value(flow+variation)+0.4*value(flow*1.7+time*0.25);
    let bank=margin+(waves-0.7)*0.17;
    let bottom=mix(vec3f(0.04,0.52,0.73),vec3f(0.065,0.81,0.803),smoothstep(-1.6,-0.27,bank));
    let water=mix(bottom,vec3f(0.61,0.95,0.82),smoothstep(-0.25,0.,bank));
    let glint=smoothstep(1.05,1.21,waves)*0.27;
    let surface=water+glint+0.074*(waves-0.7)+0.06*(variation-0.5);
    return mix(surface,vec3f(0.972,0.824,0.54),smoothstep(-0.06,0.,margin));
 }
 let light=value(p*0.27)*0.58+variation*0.31+speckle*0.11;
 let meadow=mix(vec3f(0.255,0.594,0.215),vec3f(0.754,0.886,0.32),light);
 var d=trail(p,camera.roads[4].xy,camera.roads[4].zw,camera.last.x);
 for(var i=0u;i<4u;i++){ d=min(d,trail(p,camera.roads[i].xy,camera.roads[i].zw,camera.radii[i])); }
 let brush=value(vec2f(p.x+p.y*0.42,p.y)*vec2f(17.,8.));
 d+=0.24*(variation-0.5)+0.17*(speckle-0.5)+0.08*(brush-0.5);
 let dust=mix(vec3f(0.97,0.808,0.547),vec3f(0.81,0.568,0.307),smoothstep(-0.37,0.02,d));
 let grass=meadow+vec3f(0.057,0.046,0.012)*smoothstep(0.70,0.91,brush);
 let base=mix(dust,grass,smoothstep(-0.065,0.095,d));
 let earth=mix(vec3f(0.972,0.824,0.54),base,smoothstep(0.15,0.40,margin));
 return earth+(variation-0.51)*0.064+(speckle-0.5)*0.049+(brush-0.5)*0.034;
}
@fragment fn fs(v:V)->@location(0) vec4f{
 if(v.flag== -3.){return vec4f(terrain(v.world.xz)*shading(v.world.xz),1.);}
 if(v.flag== -1.0){
   return vec4f(v.color,0.30*(1.0-smoothstep(0.14,1.0,dot(v.uv,v.uv))));
 }
 let eye=vec3f(-camera.axis.y*camera.axis.w,camera.axis.z,camera.axis.x*camera.axis.w);
 var n=normalize(v.normal);
 if(v.flag== -2. && dot(n,eye)<0.){n= -n;}
 let light=normalize(camera.light.xyz);
 let sun=clamp(dot(n,light)*0.66+0.36,0.,1.);
 var lit=v.color*mix(vec3f(0.64,0.64,0.75),vec3f(1.095,1.055,0.98),sun);
 lit+=sun*sun*vec3f(0.035,0.028,0.017);
 let p=v.world;
 if(v.flag== -4.){
    let local=v.uv*v.half_face;
    let inset=v.half_face-abs(local);
    let border=min(inset.x,inset.y);
    let bevel=1.-smoothstep(0.,min(v.half_face.y*0.6,0.032),border);
    let grain=value(local*vec2f(3.,25.)+v.color.xy*8.);
    lit+=bevel*(0.014+0.077*sun)+(grain-0.5)*0.053;
    lit*=0.96+0.04*sun;
 }
 lit*=mix(vec3f(0.81,0.795,0.85),vec3f(1.),smoothstep(0.,0.48,p.y));
 if(p.y<0.035){
    let pattern=value(p.xz*0.8)*0.125+value(p.xz*4.5)*0.047-0.09;
    lit+=pattern*vec3f(1.0,0.8,0.5);
 }
 let edge=1.0-max(0.,dot(n,eye));
 lit+=vec3f(0.062,0.05,0.028)*edge*edge*sun;
 return vec4f(lit,1.);
}
