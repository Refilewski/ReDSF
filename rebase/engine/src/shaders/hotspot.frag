#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
struct Corner { vec3 p; vec4 colour; vec2 uv; };
layout(buffer_reference,scalar) readonly buffer Mesh { Corner c[]; };
layout(push_constant,scalar) uniform GarageDraw {
    mat4 vp; Mesh vertices; uvec3 images; uint depth;
    float time, alpha; vec4 scroll, effect;
};
layout(location=0) in vec4 tint;
layout(location=1) in vec2 uv;
layout(location=2) in vec3 projected;
layout(location=0) out vec4 colour;
void main() {
    vec2 pos = projected.xy / projected.z * vec2(.5, -.5) + .5;
    float visible = 1.;
    if (depth > 0) {
        ivec2 size = textureSize(tex2[depth-1], 0);
        float scene = texelFetch(tex2[depth-1], clamp(ivec2(pos*size), ivec2(0), size-1), 0).r;
        visible = step(scene, gl_FragCoord.z);
    }
    if (effect.x == 0.) {
        vec4 c = texture(TEX(images.x, EDGE), uv) * tint;
        colour = vec4(c.rgb, 1.) * (c.a * alpha * visible);
    } else {
        // hotspot.matxml, like the token veil. Approximate the refraction in
        // texture space until the finished city can be sampled separately.
        vec2 t = uv + scroll.xy * time;
        vec2 offset = (texture(TEX(images.y, REPEAT), t).xy * 2. - 1.) * effect.x;
        vec4 c = texture(TEX(images.x, REPEAT), t + offset) * tint;
        vec3 noise = texture(TEX(images.z, REPEAT), t + scroll.zw * vec2(-time, 2.*sin(.5*time))).rgb;
        colour = vec4(effect.z*c.rgb + effect.y*effect.w*noise*(1.-c.a*alpha), 1.-effect.y)
                 * (c.a * alpha * visible);
    }
}
