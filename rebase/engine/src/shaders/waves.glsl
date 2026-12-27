// The waves of the sea, the same as in water.rs: f.sea.x time, f.sea.y how rough it is (1: a calm day)
struct Wave { vec2 d; float k, h, len; };
const float WIND=.9; const int LONG=10; // all go more or less with the wind: waves from every side make a grid. Their lengths never fit each other, so the shape does not come back
Wave wave(int i){ float n=float(i), len=47.*pow(.775,n)*(1.+.08*sin(n*5.3)), w=WIND+(.20+.045*n)*sin(n*2.4+.7); return Wave(vec2(cos(w),sin(w)),6.2832/len,.031*pow(len/38.,.16)*f.sea.y,len); }
vec2 swirl(vec2 q){ return q+vec2(sin(q.y*.011+f.sea.x*.05),sin(q.x*.013-f.sea.x*.04))*6.; }
#define TURN(w,q,i) (dot(w.d,q)*w.k+f.sea.x*sqrt(9.81*w.k)+float(i)*4.1)
// A wave has a sharp top and a wide bottom: exp(sin). x: height, y: slope
vec2 crest(float a){ float e=1.6*exp(sin(a)-1.); return vec2(e-.7453,e*cos(a)); }
// How high the water stands; wide: metres between two points of the shape, shorter waves are left out
float swell(vec2 q, float wide){ q=swirl(q); float y=0.; for(int i=0;i<LONG;i++){ Wave w=wave(i); float see=clamp(2.-wide*5./w.len,0.,1.); if(see<=0.) break; y+=crest(TURN(w,q,i)).x*w.h/w.k*see; } return y; }
const float SEA_FAR=700.; // from here on the flat shape of the game
bool wetAt(vec2 q){ return textureLod(TEX(f.wet,EDGE),q/(4.*2560.)+.5,0.).r>.02; }
