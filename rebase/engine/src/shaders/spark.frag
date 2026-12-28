#version 460
layout(location=0) in vec2 T; layout(location=1) flat in vec3 C; layout(location=0) out vec4 o;
void main(){ o=vec4(C*((1.-T.x*T.x)*smoothstep(-1.,.6,T.y)),0.); }
