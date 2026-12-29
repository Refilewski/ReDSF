/* A first script in C: the bar of the boost is filled after every jump */
#include "redsf.h"

REDSF_OUT(redsf_start) void redsf_start(void) { redsf_set("message", "The script in C runs\n4"); }

REDSF_OUT(redsf_event) void redsf_event(int which) {
    if (which == REDSF_LANDED) redsf_set("boost.points", "1000");
}
