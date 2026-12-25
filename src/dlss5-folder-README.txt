DSF Enhanced: the DLSS 5, DLAA and FSR folder (experimental)

This folder goes next to Driver.exe, as "dlss5". DSF Enhanced finds the helper and NVIDIA's
and AMD's runtimes here (HelperPath and HelperRuntime in dsf_enhanced.ini).

  dsf-dlss5-helper.exe            the 64-bit helper that runs DLSS 5, DLAA and FSR for the 32-bit game
  NVIDIA-RTX-SDKs-LICENSE.txt     NVIDIA's license for the part of the helper it covers (below)
  nvngx_dlssnr.dll                NOT included: you put it here yourself, for DLSS 5 ([DLSS5])
  nvngx_dlss.dll                  NOT included: you put it here yourself, for DLAA ([DLAA] Enable=1)
  amd_fidelityfx_loader_dx12.dll  NOT included: you put both here yourself, for FSR
  amd_fidelityfx_upscaler_dx12.dll  ([FSR] Enable=1)

Each works without the others: DLAA needs only nvngx_dlss.dll (any RTX GPU), DLSS 5 only
nvngx_dlssnr.dll (an RTX 50 GPU), FSR only AMD's two DLLs (any GPU with Direct3D 12).

nvngx_dlssnr.dll comes from NVIDIA's RTX Remix 1.6.1 release:

  https://github.com/NVIDIAGameWorks/rtx-remix/releases/tag/remix-1.6.1
  file:    rtx-remix-for-x64-games-release-remix-1.6.1.zip
  inside:  nvngx_dlssnr.dll, at the top level of the zip (version 310.9.16.0, 266,424,944 bytes)
  SHA-256: 2bc19bc09a7b89dd44f73e2ac0108fcc586e2154bdd0830f242f4f040e28789f

nvngx_dlss.dll (for DLAA) comes from NVIDIA's DLSS SDK, release v310.9.16 (use "rel", not "dev"):

  https://github.com/NVIDIA/DLSS/tree/v310.9.16/lib/Windows_x86_64/rel
  file:    nvngx_dlss.dll (version 310.9.16.0, 58,956,912 bytes)
  SHA-256: d00b5b0ab29c3ca101b70c3a5ecb3a01b7ef33766a3383a28a18623083e6123e

The two FSR DLLs come from AMD's FidelityFX SDK 2.4.0:

  https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/tree/v2.4.0/Kits/FidelityFX/signedbin
  file:    amd_fidelityfx_loader_dx12.dll (version 2.3.0.4555, 39,184 bytes)
  SHA-256: e2191d3c0828be45eb8affd4e3ec0378f2293adc345b772a7170edcf3b021ecb
  file:    amd_fidelityfx_upscaler_dx12.dll (version 4.1.2.4555, 57,664,272 bytes)
  SHA-256: aad4fccccb29084a655f9a4f9f613bd22c8c03fb4a0f8840148cc6543b4ccace

The helper refuses any other copy of these files: it checks the SHA-256, the signature (NVIDIA
Corporation or Advanced Micro Devices) and the version before it loads one.

Turning them on and off, settings, costs and known limitations: docs/dlss5-dlaa.md
in the source, https://github.com/xob0t/dsf-enhanced/blob/main/docs/dlss5-dlaa.md

Licenses

dsf-dlss5-helper.exe is built from DSF Enhanced's MIT-licensed source (dlss5/ in the
repository). It also contains NVIDIA's NGX loader (nvsdk_ngx_s.lib from the NVIDIA DLSS SDK
310.9.16, https://github.com/NVIDIA/DLSS), linked in object code form. That part is NVIDIA
software under the NVIDIA RTX SDKs license in NVIDIA-RTX-SDKs-LICENSE.txt, not under the MIT
license. NVIDIA, RTX and DLSS are trademarks of NVIDIA Corporation. This project is not
sponsored or endorsed by NVIDIA. FSR and FidelityFX are AMD's; this project is not sponsored or
endorsed by AMD either.
