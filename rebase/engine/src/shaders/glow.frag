#version 460
#extension GL_EXT_demote_to_helper_invocation : require
layout(location=0) in vec2 T; layout(location=1) flat in vec3 C; layout(location=2) flat in float K; layout(location=0) out vec4 o;
void main(){
  float d=dot(T,T); if(d>=1.) discard; float k=1.-d, far=k*k*k*.07+1.4*smoothstep(.12,.01,d); vec2 q=(T+vec2(0.,.05))/vec2(.17,.062); // the glass: 29 cm wide and 11 high
  float near=1.3*smoothstep(1.25,.55,dot(q,q))+k*k*(.016*exp(-d*22.)+.0016); o=vec4(C*mix(near,far,K),0.);
}
