@group(0) @binding(0) var landscape:texture_2d<f32>;
@group(0) @binding(1) var filterer:sampler;
struct V{
 @builtin(position) pos:vec4f,
 @location(0) uv:vec2f,
 @location(1) data:vec4f,
 @location(2) color:vec4f,
}
@vertex fn vs(@location(0) a:vec4f,@location(1) b:vec4f,@location(2) c:vec4f)->V{
 var out:V;out.pos=vec4f(a.xy,0.,1.);out.uv=a.zw;out.data=b;out.color=c;return out;
}
fn draw(v:V)->vec4f{
 let bg=textureSampleLevel(landscape,filterer,v.uv,0.);
 if(v.data.z< -1.5){
    let q=v.uv-0.5;
    return vec4f(bg.rgb*(1.028-0.30*dot(q,q)),1.);
 }
 if(v.data.z<0.){return v.color;}
 let d=abs(v.uv)-v.data.xy+v.data.z;
 let distance=length(max(d,vec2f(0.)))+min(max(d.x,d.y),0.)-v.data.z;
 return vec4f(v.color.rgb,v.color.a*(1.-smoothstep(-0.65,0.65,distance)));
}
@fragment fn fs(v:V)->@location(0) vec4f{return draw(v);}
@fragment fn srgb(v:V)->@location(0) vec4f{
 let c=draw(v);
 return vec4f(pow(max(vec3f(0.),(c.rgb+0.055)/1.055),vec3f(2.4)),c.a);
}
