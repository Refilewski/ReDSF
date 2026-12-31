#version 460
#extension GL_EXT_demote_to_helper_invocation : require
layout(location=0) in vec2 T; layout(location=1) flat in vec3 C; layout(location=0) out vec4 o;
void main(){ float d=dot(T,T); if(d>=1.) discard; float k=1.-d; o=vec4(C*(k*k*k*.25+smoothstep(.10,.03,d)),0.); }
