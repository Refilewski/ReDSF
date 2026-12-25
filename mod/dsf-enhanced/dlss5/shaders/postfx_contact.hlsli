// SPDX-License-Identifier: MIT
//
// What the contact shadow passes share.

#ifndef DSF_DLSS5_POSTFX_CONTACT_HLSLI_
#define DSF_DLSS5_POSTFX_CONTACT_HLSLI_

#include "postfx_common.hlsli"

// 1 near the camera, 0 where a short shadow would be a pixel or two and the haze has taken over.
float ContactFade(float viewZ) { return viewZ > 0.0 ? 1.0 - smoothstep(g.contactTune.x, g.contactTune.y, viewZ) : 0.0; }

#endif  // DSF_DLSS5_POSTFX_CONTACT_HLSLI_
