#version 460
layout(location=0) in vec2 T; layout(location=1) flat in vec3 C; layout(location=2) flat in float L; layout(location=0) out vec4 o;
void main(){ float a=(1.-T.x*T.x)*smoothstep(-1.,L>0.?.2:.6,T.y); if(L>0.) a*=mix(.10,1.,smoothstep(.25,.80,abs(sin(T.y*.5*L*3.14159)))); o=vec4(C*a,0.); }
