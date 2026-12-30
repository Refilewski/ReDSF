#import <os/lock.h>
#import <simd/simd.h>
// The part of metal.rs that talks to Apple's frameworks: Metal, MetalFX and the layer of the window. Plain C functions, called from one thread.
// Nothing is tracked by Metal itself: resources are found by address, so every encoder waits for one fence and passes it on, and inside a compute encoder
// there are barriers where the engine asks for them (mt_wait). All resources are in one residency set of the queue.
#import <AppKit/AppKit.h>
#import <Metal/Metal.h>
#import <MetalFX/MetalFX.h>
#import <QuartzCore/CAMetalLayer.h>

enum { PUSH = 0, TEXTURES = 1, STORES = 2, WORLD = 3, FRAMES = 2, SAMPLES = 1024 };
typedef struct { void *obj; uint64_t at; void *map; } Buf;

@interface Pipe : NSObject
@property id<MTLComputePipelineState> compute; @property id<MTLRenderPipelineState> render; @property id<MTLDepthStencilState> depth;
@property MTLSize threads; @property MTLCullMode cull; @property MTLPrimitiveType shape;
@end
@implementation Pipe
@end

static id<MTLDevice> D; static id<MTLCommandQueue> Q; static id<MTLResidencySet> R; static BOOL moved; static id<MTLFence> F; static id<MTLCommandBuffer> C;
static id<MTLComputeCommandEncoder> EC; static id<MTLRenderCommandEncoder> ER; static id<MTLBlitCommandEncoder> EB; static id<MTLAccelerationStructureCommandEncoder> EA;
static id<MTLBuffer> tex_, store_; static id<MTLSamplerState> smp[10]; static id<MTLAccelerationStructure> world_; static BOOL busy; static Pipe *pipe_;
static id<MTLCounterSampleBuffer> clock_[FRAMES]; static NSUInteger ticks[FRAMES]; static int frame_;
static NSMutableDictionary<NSNumber *, id<MTLRenderPipelineState>> *blits; static NSMutableDictionary<NSNumber *, id<MTLLibrary>> *libraries; static char fault[1024];

static id obj(void *p) { return (__bridge id)p; }
static void *keep(id o) { return o ? (void *)CFBridgingRetain(o) : NULL; }
static void say(NSError *e, NSString *what) { snprintf(fault, sizeof fault, "%s: %s", what.UTF8String, e ? e.localizedDescription.UTF8String : "no answer"); }
const char *mt_fault(void) { return fault; }
static void live(id<MTLAllocation> a) { [R addAllocation:a]; moved = YES; }

// ---- encoders
static void close_(void) {
    if (EC) { [EC updateFence:F]; [EC endEncoding]; EC = nil; }
    if (ER) { [ER updateFence:F afterStages:MTLRenderStageFragment]; [ER endEncoding]; ER = nil; }
    if (EB) { [EB updateFence:F]; [EB endEncoding]; EB = nil; }
    if (EA) { [EA updateFence:F]; [EA endEncoding]; EA = nil; }
    busy = NO; pipe_ = nil;
}
static NSUInteger stamp(void) { NSUInteger n = ticks[frame_]; if (!clock_[frame_] || n + 2 > SAMPLES) return NSNotFound; ticks[frame_] = n + 2; return n; }
static id<MTLComputeCommandEncoder> compute(void) {
    if (EC) return EC; close_(); MTLComputePassDescriptor *d = [MTLComputePassDescriptor computePassDescriptor]; d.dispatchType = MTLDispatchTypeConcurrent; NSUInteger n = stamp();
    if (n != NSNotFound) { d.sampleBufferAttachments[0].sampleBuffer = clock_[frame_]; d.sampleBufferAttachments[0].startOfEncoderSampleIndex = n; d.sampleBufferAttachments[0].endOfEncoderSampleIndex = n + 1; }
    EC = [C computeCommandEncoderWithDescriptor:d]; [EC waitForFence:F]; [EC setBuffer:tex_ offset:0 atIndex:TEXTURES]; [EC setBuffer:store_ offset:0 atIndex:STORES]; [EC setSamplerStates:smp withRange:NSMakeRange(0, 10)];
    if (world_) [EC setAccelerationStructure:world_ atBufferIndex:WORLD]; return EC;
}
static id<MTLBlitCommandEncoder> blit(void) {
    if (EB) return EB; close_(); MTLBlitPassDescriptor *d = [MTLBlitPassDescriptor blitPassDescriptor]; NSUInteger n = stamp();
    if (n != NSNotFound) { d.sampleBufferAttachments[0].sampleBuffer = clock_[frame_]; d.sampleBufferAttachments[0].startOfEncoderSampleIndex = n; d.sampleBufferAttachments[0].endOfEncoderSampleIndex = n + 1; }
    EB = [C blitCommandEncoderWithDescriptor:d]; [EB waitForFence:F]; return EB;
}
static id<MTLAccelerationStructureCommandEncoder> accel(void) {
    if (EA) return EA; close_(); MTLAccelerationStructurePassDescriptor *d = [MTLAccelerationStructurePassDescriptor accelerationStructurePassDescriptor]; NSUInteger n = stamp();
    if (n != NSNotFound) { d.sampleBufferAttachments[0].sampleBuffer = clock_[frame_]; d.sampleBufferAttachments[0].startOfEncoderSampleIndex = n; d.sampleBufferAttachments[0].endOfEncoderSampleIndex = n + 1; }
    EA = [C accelerationStructureCommandEncoderWithDescriptor:d]; [EA waitForFence:F]; return EA;
}
static id<MTLRenderCommandEncoder> render(MTLRenderPassDescriptor *d) {
    close_(); NSUInteger n = stamp();
    if (n != NSNotFound) { MTLRenderPassSampleBufferAttachmentDescriptor *a = d.sampleBufferAttachments[0]; a.sampleBuffer = clock_[frame_]; a.startOfVertexSampleIndex = n; a.endOfVertexSampleIndex = MTLCounterDontSample; a.startOfFragmentSampleIndex = MTLCounterDontSample; a.endOfFragmentSampleIndex = n + 1; }
    ER = [C renderCommandEncoderWithDescriptor:d]; [ER waitForFence:F beforeStages:MTLRenderStageVertex]; return ER;
}
void mt_wait(void) { if (EC) { if (busy) [EC memoryBarrierWithScope:MTLBarrierScopeBuffers | MTLBarrierScopeTextures]; busy = NO; } else if (EB || EA) close_(); }

// ---- the card
/// rays: 0 no, 1 slow (worked out by the shader cores), 2 made for it
bool mt_start(char *name, size_t room, int *rays, uint64_t *memory, bool *fx) { @autoreleasepool {
    D = MTLCreateSystemDefaultDevice(); if (!D) { say(nil, @"This Mac has no Metal"); return false; } if (![D supportsFamily:MTLGPUFamilyMetal3] || !D.supportsBCTextureCompression) { say(nil, @"ReDSF needs a Mac with Apple silicon"); return false; }
    NSError *e = nil; Q = [D newCommandQueue]; F = [D newFence]; MTLResidencySetDescriptor *s = [MTLResidencySetDescriptor new]; s.initialCapacity = 4096; R = [D newResidencySetWithDescriptor:s error:&e]; if (!R) { say(e, @"the list of resources"); return false; } [Q addResidencySet:R];
    snprintf(name, room, "%s", D.name.UTF8String); *rays = !D.supportsRaytracing ? 0 : [D supportsFamily:MTLGPUFamilyApple9] ? 2 : 1; *memory = D.recommendedMaxWorkingSetSize; *fx = [MTLFXTemporalScalerDescriptor supportsDevice:D];
    // the same ten as in gpu.rs: repeats, smooth, anisotropy, smaller versions
    const float m[10][4] = {{1,1,16,1000},{0,1,16,1000},{0,1,0,0},{0,0,0,0},{1,1,0,1000},{1,0,0,0},{1,1,4,1000},{1,1,8,1000},{1,1,4,0},{1,1,8,0}};
    for (int i = 0; i < 10; i++) { MTLSamplerDescriptor *d = [MTLSamplerDescriptor new]; d.minFilter = d.magFilter = m[i][1] ? MTLSamplerMinMagFilterLinear : MTLSamplerMinMagFilterNearest; d.mipFilter = m[i][3] > 0 ? MTLSamplerMipFilterLinear : MTLSamplerMipFilterNearest;
        d.sAddressMode = d.tAddressMode = d.rAddressMode = m[i][0] ? MTLSamplerAddressModeRepeat : MTLSamplerAddressModeClampToEdge; d.maxAnisotropy = m[i][2] > 0 ? m[i][2] : 1; d.lodMaxClamp = m[i][3] > 0 ? m[i][3] : 16; d.supportArgumentBuffers = YES; smp[i] = [D newSamplerStateWithDescriptor:d]; }
    if ([D supportsCounterSampling:MTLCounterSamplingPointAtStageBoundary]) for (id<MTLCounterSet> c in D.counterSets) if ([c.name isEqualToString:MTLCommonCounterSetTimestamp]) for (int i = 0; i < FRAMES; i++) {
        MTLCounterSampleBufferDescriptor *d = [MTLCounterSampleBufferDescriptor new]; d.counterSet = c; d.storageMode = MTLStorageModeShared; d.sampleCount = SAMPLES; clock_[i] = [D newCounterSampleBufferWithDescriptor:d error:nil]; }
    blits = [NSMutableDictionary new]; libraries = [NSMutableDictionary new]; return true;
} }
uint64_t mt_memory(void) { return D.currentAllocatedSize; }
/// The two lists of pictures, made in metal.rs
void mt_lists(void *tex, void *store) { tex_ = obj(tex); store_ = obj(store); }

// ---- memory
Buf mt_buffer(uint64_t size) { @autoreleasepool { id<MTLBuffer> b = [D newBufferWithLength:MAX(size, 16) options:MTLResourceStorageModeShared | MTLResourceHazardTrackingModeUntracked]; if (!b) return (Buf){0}; live(b); return (Buf){keep(b), b.gpuAddress, b.contents}; } }
/// Of anything made here. kind 1: it is in the list of resources
void mt_free(void *p, int kind) { @autoreleasepool { if (!p) return; id o = CFBridgingRelease(p); if (kind) { [R removeAllocation:o]; moved = YES; } } }

/// The numbers of Vulkan's formats are the ones the engine knows
static MTLPixelFormat format(int vk) {
    switch (vk) { case 9: return MTLPixelFormatR8Unorm; case 13: return MTLPixelFormatR8Uint; case 16: return MTLPixelFormatRG8Unorm; case 37: return MTLPixelFormatRGBA8Unorm; case 43: return MTLPixelFormatRGBA8Unorm_sRGB; case 44: return MTLPixelFormatBGRA8Unorm; case 50: return MTLPixelFormatBGRA8Unorm_sRGB;
        case 64: return MTLPixelFormatRGB10A2Unorm; case 70: return MTLPixelFormatR16Unorm; case 74: return MTLPixelFormatR16Uint; case 76: return MTLPixelFormatR16Float; case 77: return MTLPixelFormatRG16Unorm; case 78: return MTLPixelFormatRG16Snorm; case 83: return MTLPixelFormatRG16Float; case 91: return MTLPixelFormatRGBA16Unorm; case 92: return MTLPixelFormatRGBA16Snorm; case 97: return MTLPixelFormatRGBA16Float;
        case 98: return MTLPixelFormatR32Uint; case 100: return MTLPixelFormatR32Float; case 103: return MTLPixelFormatRG32Float; case 109: return MTLPixelFormatRGBA32Float; case 122: return MTLPixelFormatRG11B10Float; case 123: return MTLPixelFormatRGB9E5Float; case 126: return MTLPixelFormatDepth32Float;
        case 133: return MTLPixelFormatBC1_RGBA; case 134: return MTLPixelFormatBC1_RGBA_sRGB; case 137: return MTLPixelFormatBC3_RGBA; case 138: return MTLPixelFormatBC3_RGBA_sRGB; } return MTLPixelFormatInvalid;
}
static int block(MTLPixelFormat f) { return f >= MTLPixelFormatBC1_RGBA && f <= MTLPixelFormatBC3_RGBA_sRGB ? 4 : 1; }
/// Bytes of a pixel, or of a block of 4x4
static int size_(MTLPixelFormat f) {
    switch (f) { case MTLPixelFormatR8Unorm: case MTLPixelFormatR8Uint: return 1; case MTLPixelFormatRG8Unorm: case MTLPixelFormatR16Unorm: case MTLPixelFormatR16Uint: case MTLPixelFormatR16Float: return 2; case MTLPixelFormatRGBA16Unorm: case MTLPixelFormatRGBA16Snorm: case MTLPixelFormatRGBA16Float: case MTLPixelFormatRG32Float: case MTLPixelFormatBC1_RGBA: case MTLPixelFormatBC1_RGBA_sRGB: return 8;
        case MTLPixelFormatRGBA32Float: case MTLPixelFormatBC3_RGBA: case MTLPixelFormatBC3_RGBA_sRGB: return 16; default: return 4; }
}
/// store: written by shaders. Pictures that are drawn into or written are empty at first
void *mt_picture(uint32_t w, uint32_t h, uint32_t d, uint32_t levels, uint32_t samples, int vk, bool target, bool store, uint64_t *id_) { @autoreleasepool {
    MTLPixelFormat f = format(vk); if (f == MTLPixelFormatInvalid) { snprintf(fault, sizeof fault, "pictures of the format %d are not known here", vk); return NULL; }
    MTLTextureDescriptor *t = [MTLTextureDescriptor new]; t.textureType = d > 1 ? MTLTextureType3D : samples > 1 ? MTLTextureType2DMultisample : MTLTextureType2D; t.pixelFormat = f; t.width = w; t.height = h; t.depth = d; t.mipmapLevelCount = levels; t.sampleCount = samples; t.storageMode = MTLStorageModePrivate; t.hazardTrackingMode = MTLHazardTrackingModeUntracked;
    t.usage = MTLTextureUsageShaderRead; if (store) { t.usage |= MTLTextureUsageShaderWrite; if (levels > 1) t.usage |= MTLTextureUsagePixelFormatView; if (f == MTLPixelFormatR32Uint) t.usage |= MTLTextureUsageShaderAtomic; } if (block(f) == 1 && f != MTLPixelFormatRGB9E5Float) t.usage |= MTLTextureUsageRenderTarget;
    id<MTLTexture> x = [D newTextureWithDescriptor:t]; if (!x) { snprintf(fault, sizeof fault, "The graphics card has no more memory for a picture of %ux%u", w, h); return NULL; } live(x); *id_ = x.gpuResourceID._impl;
    if (target && (t.usage & MTLTextureUsageRenderTarget)) for (uint32_t l = 0; l < levels; l++) for (uint32_t z = 0; z < MAX(d >> l, 1); z++) { MTLRenderPassDescriptor *p = [MTLRenderPassDescriptor renderPassDescriptor]; MTLRenderPassAttachmentDescriptor *a = f == MTLPixelFormatDepth32Float ? (id)p.depthAttachment : (id)p.colorAttachments[0]; if (f == MTLPixelFormatDepth32Float) p.depthAttachment.clearDepth = 0; else p.colorAttachments[0].clearColor = MTLClearColorMake(0, 0, 0, 0);
        a.texture = x; a.level = l; a.depthPlane = z; a.loadAction = MTLLoadActionClear; a.storeAction = MTLStoreActionStore; render(p); close_(); }
    return keep(x);
} }
void *mt_level(void *p, uint32_t level, uint64_t *id_) { @autoreleasepool { id<MTLTexture> t = obj(p); id<MTLTexture> v = [t newTextureViewWithPixelFormat:t.pixelFormat textureType:t.textureType levels:NSMakeRange(level, 1) slices:NSMakeRange(0, 1)]; *id_ = v.gpuResourceID._impl; return keep(v); } }

// ---- shaders
static id<MTLFunction> shader(const char *src, size_t len, const uint32_t *spec, int n) {
    NSNumber *key = @((uintptr_t)src); id<MTLLibrary> l = libraries[key]; NSError *e = nil;
    if (!l) { MTLCompileOptions *o = [MTLCompileOptions new]; o.languageVersion = MTLLanguageVersion3_2; o.mathMode = MTLMathModeFast; l = [D newLibraryWithSource:[[NSString alloc] initWithBytes:src length:len encoding:NSUTF8StringEncoding] options:o error:&e]; if (!l) { say(e, @"a shader"); return nil; } libraries[key] = l; }
    MTLFunctionConstantValues *v = [MTLFunctionConstantValues new]; for (int i = 0; i < n; i++) [v setConstantValue:&spec[i] type:MTLDataTypeInt atIndex:i]; id<MTLFunction> f = [l newFunctionWithName:@"main0" constantValues:v error:&e]; if (!f) say(e, @"a shader"); return f;
}
void *mt_compute(const char *src, size_t len, const uint32_t *spec, int n, const uint32_t *threads) { @autoreleasepool {
    id<MTLFunction> f = shader(src, len, spec, n); if (!f) return NULL; NSError *e = nil; Pipe *p = [Pipe new]; p.compute = [D newComputePipelineStateWithFunction:f error:&e]; if (!p.compute) { say(e, @"a shader"); return NULL; } p.threads = MTLSizeMake(threads[0], threads[1], threads[2]); return keep(p);
} }
typedef struct { bool depth, test, write, cull, blend, strip, cover; int samples; } How;
void *mt_graphics(const char *vs, size_t vn, const char *fs, size_t fn, const int *colours, int n, const How *h) { @autoreleasepool {
    id<MTLFunction> v = shader(vs, vn, NULL, 0), f = shader(fs, fn, NULL, 0); if (!v || !f) return NULL; MTLRenderPipelineDescriptor *d = [MTLRenderPipelineDescriptor new]; d.vertexFunction = v; d.fragmentFunction = f; d.rasterSampleCount = h->samples; if (h->depth) d.depthAttachmentPixelFormat = MTLPixelFormatDepth32Float; d.inputPrimitiveTopology = MTLPrimitiveTopologyClassTriangle;
    for (int i = 0; i < n; i++) { MTLRenderPipelineColorAttachmentDescriptor *c = d.colorAttachments[i]; c.pixelFormat = format(colours[i]); if (h->blend) { c.blendingEnabled = YES; c.sourceRGBBlendFactor = MTLBlendFactorOne; c.destinationRGBBlendFactor = MTLBlendFactorOneMinusSourceAlpha; c.sourceAlphaBlendFactor = h->cover ? MTLBlendFactorZero : MTLBlendFactorOne; c.destinationAlphaBlendFactor = MTLBlendFactorOneMinusSourceAlpha; } }
    NSError *e = nil; Pipe *p = [Pipe new]; p.render = [D newRenderPipelineStateWithDescriptor:d error:&e]; if (!p.render) { say(e, @"a shader"); return NULL; } p.cull = h->cull ? MTLCullModeBack : MTLCullModeNone; p.shape = h->strip ? MTLPrimitiveTypeTriangleStrip : MTLPrimitiveTypeTriangle;
    if (h->depth) { MTLDepthStencilDescriptor *s = [MTLDepthStencilDescriptor new]; s.depthCompareFunction = h->test ? MTLCompareFunctionGreaterEqual : MTLCompareFunctionAlways; s.depthWriteEnabled = h->write && h->test; p.depth = [D newDepthStencilStateWithDescriptor:s]; } return keep(p);
} }

// ---- frames
void mt_open(int frame, bool first) { @autoreleasepool { frame_ = frame; if (first) ticks[frame] = 0; C = [Q commandBuffer]; } }
/// Sends what is written so far. The answer is for mt_done
void *mt_send(void) { @autoreleasepool { close_(); if (moved) { [R commit]; [R requestResidency]; moved = NO; } id<MTLCommandBuffer> c = C; C = nil; [c commit]; return keep(c); } }
/// Waits for it. false: the card stopped, see mt_fault
bool mt_done(void *p) { @autoreleasepool { id<MTLCommandBuffer> c = CFBridgingRelease(p); [c waitUntilCompleted]; if (c.error) { say(c.error, @"drawing"); return false; } return true; } }
/// Ends a part whose time is measured; its number for mt_times
uint32_t mt_mark(void) { close_(); return ticks[frame_] ? (uint32_t)ticks[frame_] - 1 : 0; }
/// When each of the marks was reached, in ns
void mt_times(int frame, const uint32_t *marks, uint64_t *out, int n) { @autoreleasepool {
    memset(out, 0, n * 8); NSUInteger all = ticks[frame]; if (!clock_[frame] || !all) return; NSData *d = [clock_[frame] resolveCounterRange:NSMakeRange(0, all)]; if (d.length < all * sizeof(MTLCounterResultTimestamp)) return;
    const MTLCounterResultTimestamp *t = d.bytes; for (int i = 0; i < n; i++) if (marks[i] < all && t[marks[i]].timestamp != MTLCounterErrorValue) out[i] = t[marks[i]].timestamp;
} }

// ---- drawing
void mt_bind(void *p) {
    Pipe *q = obj(p); if (q.compute) { [compute() setComputePipelineState:q.compute]; pipe_ = q; return; } if (!ER) return; pipe_ = q; [ER setRenderPipelineState:q.render]; [ER setCullMode:q.cull]; if (q.depth) [ER setDepthStencilState:q.depth];
}
void mt_push(const void *v, size_t n) { size_t k = (n + 15) & ~(size_t)15; char b[256] = {0}; memcpy(b, v, n); if (ER) { [ER setVertexBytes:b length:k atIndex:PUSH]; [ER setFragmentBytes:b length:k atIndex:PUSH]; } else [compute() setBytes:b length:k atIndex:PUSH]; }
void mt_dispatch(uint32_t x, uint32_t y, uint32_t z) { [compute() dispatchThreadgroups:MTLSizeMake(x, y, z) threadsPerThreadgroup:pipe_.threads]; busy = YES; }
void mt_pass(void *const *colours, const bool *clear, int n, void *depth, bool far_) { @autoreleasepool {
    MTLRenderPassDescriptor *d = [MTLRenderPassDescriptor renderPassDescriptor]; for (int i = 0; i < n; i++) { d.colorAttachments[i].texture = obj(colours[i]); d.colorAttachments[i].loadAction = clear[i] ? MTLLoadActionClear : MTLLoadActionLoad; d.colorAttachments[i].storeAction = MTLStoreActionStore; d.colorAttachments[i].clearColor = MTLClearColorMake(0, 0, 0, 0); }
    if (depth) { d.depthAttachment.texture = obj(depth); d.depthAttachment.loadAction = far_ ? MTLLoadActionClear : MTLLoadActionLoad; d.depthAttachment.storeAction = MTLStoreActionStore; d.depthAttachment.clearDepth = 0; }
    render(d); [ER setFrontFacingWinding:MTLWindingCounterClockwise]; [ER setVertexBuffer:tex_ offset:0 atIndex:TEXTURES]; [ER setFragmentBuffer:tex_ offset:0 atIndex:TEXTURES]; [ER setVertexBuffer:store_ offset:0 atIndex:STORES]; [ER setFragmentBuffer:store_ offset:0 atIndex:STORES]; [ER setVertexSamplerStates:smp withRange:NSMakeRange(0, 10)]; [ER setFragmentSamplerStates:smp withRange:NSMakeRange(0, 10)];
    if (world_) { [ER setVertexAccelerationStructure:world_ atBufferIndex:WORLD]; [ER setFragmentAccelerationStructure:world_ atBufferIndex:WORLD]; }
} }
void mt_pass_end(void) { close_(); }
void mt_draw(uint32_t first, uint32_t points, uint32_t times) { if (times) [ER drawPrimitives:pipe_.shape vertexStart:first vertexCount:points instanceCount:times]; }
void mt_draw_indexed(void *index, uint64_t at, uint32_t count, uint32_t first, uint32_t base) { if (count) [ER drawIndexedPrimitives:pipe_.shape indexCount:count indexType:MTLIndexTypeUInt32 indexBuffer:obj(index) indexBufferOffset:at + first * 4ull instanceCount:1 baseVertex:0 baseInstance:base]; }
void mt_draw_list(void *index, uint64_t at, void *list, uint64_t from, uint32_t n, uint32_t stride) { id<MTLBuffer> i = obj(index), l = obj(list); for (uint32_t k = 0; k < n; k++) [ER drawIndexedPrimitives:pipe_.shape indexType:MTLIndexTypeUInt32 indexBuffer:i indexBufferOffset:at indirectBuffer:l indirectBufferOffset:from + k * (uint64_t)stride]; }

// ---- copies
void mt_copy(void *from, uint64_t a, void *to, uint64_t b, uint64_t n) { [blit() copyFromBuffer:obj(from) sourceOffset:a toBuffer:obj(to) destinationOffset:b size:n]; }
void mt_fill_picture(void *from, uint64_t at, void *to, uint32_t level, uint32_t x, uint32_t y, uint32_t w, uint32_t h, uint32_t d) {
    id<MTLTexture> t = obj(to); int b = block(t.pixelFormat), s = size_(t.pixelFormat); NSUInteger row = (w + b - 1) / b * s; [blit() copyFromBuffer:obj(from) sourceOffset:at sourceBytesPerRow:row sourceBytesPerImage:row * ((h + b - 1) / b) sourceSize:MTLSizeMake(w, h, d) toTexture:t destinationSlice:0 destinationLevel:level destinationOrigin:MTLOriginMake(x, y, 0)];
}
/// Bytes of a pixel, for the room that mt_read needs
int mt_pixel(void *p) { return size_(((id<MTLTexture>)obj(p)).pixelFormat); }
void mt_read(void *from, void *to) { id<MTLTexture> t = obj(from); NSUInteger row = t.width * size_(t.pixelFormat); [blit() copyFromTexture:t sourceSlice:0 sourceLevel:0 sourceOrigin:MTLOriginMake(0, 0, 0) sourceSize:MTLSizeMake(t.width, t.height, 1) toBuffer:obj(to) destinationOffset:0 destinationBytesPerRow:row destinationBytesPerImage:row * t.height]; }
void mt_shrink(void *p) { id<MTLTexture> t = obj(p); if (t.mipmapLevelCount > 1) { mt_wait(); [blit() generateMipmapsForTexture:t]; } }
static NSString *const STRETCH = @"#include <metal_stdlib>\nusing namespace metal; struct V { float4 p [[position]]; float2 u; };\n"
    "vertex V v(uint i [[vertex_id]], constant float4 &r [[buffer(0)]]) { float2 a = float2((i << 1) & 2, i & 2); return { float4(a.x * 2 - 1, 1 - a.y * 2, 0, 1), r.xy + a * r.zw }; }\n"
    "fragment float4 f(V i [[stage_in]], texture2d<float> t [[texture(0)]]) { constexpr sampler s(filter::linear, address::clamp_to_edge); return t.sample(s, i.u, level(0)); }";
static bool stretch(id<MTLTexture> from, const float *part, id<MTLTexture> to) {
    NSNumber *k = @(to.pixelFormat); id<MTLRenderPipelineState> s = blits[k]; NSError *e = nil;
    if (!s) { static id<MTLLibrary> l; if (!l) l = [D newLibraryWithSource:STRETCH options:nil error:&e]; MTLRenderPipelineDescriptor *d = [MTLRenderPipelineDescriptor new]; d.vertexFunction = [l newFunctionWithName:@"v"]; d.fragmentFunction = [l newFunctionWithName:@"f"]; d.colorAttachments[0].pixelFormat = to.pixelFormat; s = [D newRenderPipelineStateWithDescriptor:d error:&e]; if (!s) { say(e, @"a copy"); return false; } blits[k] = s; }
    MTLRenderPassDescriptor *p = [MTLRenderPassDescriptor renderPassDescriptor]; p.colorAttachments[0].texture = to; p.colorAttachments[0].loadAction = MTLLoadActionDontCare; p.colorAttachments[0].storeAction = MTLStoreActionStore; float r[4] = {part[0] / from.width, part[1] / from.height, part[2] / from.width, part[3] / from.height};
    id<MTLRenderCommandEncoder> c = render(p); [c setRenderPipelineState:s]; [c setVertexBytes:r length:16 atIndex:0]; [c setFragmentTexture:from atIndex:0]; [c drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:3]; close_(); return true;
}
/// part: x, y, width, height of what is taken
bool mt_stretch(void *from, const float *part, void *to) { @autoreleasepool {
    id<MTLTexture> a = obj(from), b = obj(to); if (a.pixelFormat == b.pixelFormat && part[2] == b.width && part[3] == b.height) { mt_wait(); [blit() copyFromTexture:a sourceSlice:0 sourceLevel:0 sourceOrigin:MTLOriginMake(part[0], part[1], 0) sourceSize:MTLSizeMake(b.width, b.height, 1) toTexture:b destinationSlice:0 destinationLevel:0 destinationOrigin:MTLOriginMake(0, 0, 0)]; close_(); return true; } return stretch(a, part, b);
} }

// ---- the window
/// How evenly the screen really showed the pictures: how many stood much longer than usual, and the longest, in ms. Counted by the system's own times, which the processor's do not tell
static os_unfair_lock evenly = OS_UNFAIR_LOCK_INIT; static double shown_, usual_, longest_; static uint32_t stood_;
static void stood(double at) { os_unfair_lock_lock(&evenly); double d = at - shown_; if (at > 0) { if (shown_ > 0 && d > 0 && d < 1) { if (usual_ > 0 && d > usual_ * 1.6) { stood_++; longest_ = MAX(longest_, d); } usual_ = usual_ > 0 ? usual_ + (MIN(d, usual_ * 2) - usual_) * 0.05 : d; } shown_ = at; } os_unfair_lock_unlock(&evenly); }
uint32_t mt_stood(double *longest) { os_unfair_lock_lock(&evenly); uint32_t n = stood_; *longest = longest_ * 1e3; stood_ = 0; longest_ = 0; os_unfair_lock_unlock(&evenly); return n; }
/// Shows the picture with everything that is written so far. false: the window has no room for one now
bool mt_show(void *layer, void *from, uint32_t w, uint32_t h, bool wait, bool more) { @autoreleasepool {
    CAMetalLayer *l = obj(layer); if (l.device != D) { l.device = D; l.pixelFormat = MTLPixelFormatBGRA8Unorm; l.framebufferOnly = YES; l.opaque = YES; l.allowsNextDrawableTimeout = YES; CGColorSpaceRef s = CGColorSpaceCreateWithName(kCGColorSpaceSRGB); l.colorspace = s; CGColorSpaceRelease(s); }
    if (l.displaySyncEnabled != wait) l.displaySyncEnabled = wait; if (l.maximumDrawableCount != 3) l.maximumDrawableCount = 3; (void)more; if (l.drawableSize.width != w || l.drawableSize.height != h) l.drawableSize = CGSizeMake(w, h);
    id<CAMetalDrawable> d = [l nextDrawable]; if (!d) return false; id<MTLTexture> t = obj(from); float all[4] = {0, 0, t.width, t.height}; if (!stretch(t, all, d.texture)) return false; [d addPresentedHandler:^(id<MTLDrawable> q) { stood(q.presentedTime); }]; [C presentDrawable:d]; return true;
} }

// ---- ray tracing
typedef struct { void *points; uint64_t points_at; uint64_t stride; void *index; uint64_t index_at; uint32_t count; bool solid; } Shape;
static MTLPrimitiveAccelerationStructureDescriptor *shapes(const Shape *s, int n, bool quick) {
    NSMutableArray *g = [NSMutableArray new]; for (int i = 0; i < n; i++) { MTLAccelerationStructureTriangleGeometryDescriptor *t = [MTLAccelerationStructureTriangleGeometryDescriptor descriptor]; t.vertexBuffer = obj(s[i].points); t.vertexBufferOffset = s[i].points_at; t.vertexStride = s[i].stride; t.vertexFormat = MTLAttributeFormatFloat3; t.triangleCount = s[i].count / 3; t.opaque = s[i].solid; t.allowDuplicateIntersectionFunctionInvocation = NO; if (s[i].index) { t.indexBuffer = obj(s[i].index); t.indexBufferOffset = s[i].index_at; t.indexType = MTLIndexTypeUInt32; } [g addObject:t]; }
    MTLPrimitiveAccelerationStructureDescriptor *d = [MTLPrimitiveAccelerationStructureDescriptor descriptor]; d.geometryDescriptors = g; if (quick) d.usage = MTLAccelerationStructureUsagePreferFastBuild; return d;
}
static MTLAccelerationStructureDescriptor *asked; // between the question for the size and the building
/// Asks how much room is needed: for the structure, and for the work
void mt_shapes(const Shape *s, int n, bool quick, uint64_t *size, uint64_t *work) { @autoreleasepool { asked = shapes(s, n, quick); MTLAccelerationStructureSizes z = [D accelerationStructureSizesWithDescriptor:asked]; *size = z.accelerationStructureSize; *work = z.buildScratchBufferSize; } }
void mt_stands(void *list, uint64_t at, int n, void *const *kinds, int k, uint64_t *size, uint64_t *work) { @autoreleasepool {
    NSMutableArray *a = [NSMutableArray new]; for (int i = 0; i < k; i++) [a addObject:obj(kinds[i])]; MTLInstanceAccelerationStructureDescriptor *d = [MTLInstanceAccelerationStructureDescriptor descriptor]; d.instancedAccelerationStructures = a; d.instanceCount = n; d.instanceDescriptorBuffer = obj(list); d.instanceDescriptorBufferOffset = at; d.instanceDescriptorType = MTLAccelerationStructureInstanceDescriptorTypeUserID; d.instanceDescriptorStride = sizeof(MTLAccelerationStructureUserIDInstanceDescriptor);
    asked = d; MTLAccelerationStructureSizes z = [D accelerationStructureSizesWithDescriptor:d]; *size = z.accelerationStructureSize; *work = z.buildScratchBufferSize;
} }
void *mt_build(uint64_t size, void *work, uint64_t at) { @autoreleasepool { id<MTLAccelerationStructure> a = [D newAccelerationStructureWithSize:size]; if (!a) { say(nil, @"a structure for rays"); return NULL; } live(a); [accel() buildAccelerationStructure:a descriptor:asked scratchBuffer:obj(work) scratchBufferOffset:at]; asked = nil; return keep(a); } }
void mt_world(void *a) { world_ = obj(a); }
void mt_measure(void *a, void *to, uint64_t at) { [accel() writeCompactedAccelerationStructureSize:obj(a) toBuffer:obj(to) offset:at sizeDataType:MTLDataTypeULong]; }
void *mt_press(void *a, uint64_t size) { @autoreleasepool { id<MTLAccelerationStructure> b = [D newAccelerationStructureWithSize:size]; if (!b) { say(nil, @"a structure for rays"); return NULL; } live(b); [accel() copyAndCompactAccelerationStructure:obj(a) toAccelerationStructure:b]; return keep(b); } }

// ---- MetalFX
bool mt_fx_there(bool between) { @autoreleasepool { id<MTLDevice> d = D ?: MTLCreateSystemDefaultDevice(); return d && (between ? [MTLFXFrameInterpolatorDescriptor supportsDevice:d] : [MTLFXTemporalScalerDescriptor supportsDevice:d]); } }
/// What one frame looked like. jitter in pixels of the small picture, y down; depth: 1 is near, 0 endlessly far; motion in parts of the picture, to where it was
typedef struct { void *colour, *depth, *motion, *out, *before; float jitter[2], near, angle, ms; bool fresh; float at[3], up[3], right[3], ahead[3]; } View;
void *mt_fx_larger(uint32_t w, uint32_t h, uint32_t to_w, uint32_t to_h, int colour, int depth, int motion, int out) { @autoreleasepool {
    MTLFXTemporalScalerDescriptor *d = [MTLFXTemporalScalerDescriptor new]; d.inputWidth = w; d.inputHeight = h; d.outputWidth = to_w; d.outputHeight = to_h; d.colorTextureFormat = format(colour); d.depthTextureFormat = format(depth); d.motionTextureFormat = format(motion); d.outputTextureFormat = format(out); d.autoExposureEnabled = NO; d.requiresSynchronousInitialization = NO;
    id<MTLFXTemporalScaler> s = [d newTemporalScalerWithDevice:D]; if (!s) { say(nil, @"MetalFX"); return NULL; } s.depthReversed = YES; return keep(s);
} }
void mt_fx_larger_go(void *p, const View *v) { @autoreleasepool {
    id<MTLFXTemporalScaler> s = obj(p); id<MTLTexture> c = obj(v->colour); close_(); s.colorTexture = c; s.depthTexture = obj(v->depth); s.motionTexture = obj(v->motion); s.outputTexture = obj(v->out); s.inputContentWidth = c.width; s.inputContentHeight = c.height; s.motionVectorScaleX = c.width; s.motionVectorScaleY = c.height; s.jitterOffsetX = v->jitter[0]; s.jitterOffsetY = v->jitter[1]; s.reset = v->fresh; s.fence = F; [s encodeToCommandBuffer:C];
} }
void *mt_fx_between(void *larger, uint32_t w, uint32_t h, uint32_t to_w, uint32_t to_h, int colour, int depth, int motion) { @autoreleasepool {
    MTLFXFrameInterpolatorDescriptor *d = [MTLFXFrameInterpolatorDescriptor new]; if (![MTLFXFrameInterpolatorDescriptor supportsDevice:D]) { say(nil, @"MetalFX has no frame generation on this Mac"); return NULL; } d.inputWidth = w; d.inputHeight = h; d.outputWidth = to_w; d.outputHeight = to_h; d.colorTextureFormat = d.outputTextureFormat = format(colour); d.depthTextureFormat = format(depth); d.motionTextureFormat = format(motion); if (larger) d.scaler = obj(larger);
    id<MTLFXFrameInterpolator> s = [d newFrameInterpolatorWithDevice:D]; if (!s) { say(nil, @"MetalFX, frame generation"); return NULL; } s.depthReversed = YES; return keep(s);
} }
void mt_fx_between_go(void *p, const View *v) { @autoreleasepool {
    id<MTLFXFrameInterpolator> s = obj(p); id<MTLTexture> c = obj(v->colour), m = obj(v->motion); close_(); s.colorTexture = c; s.prevColorTexture = obj(v->before); s.depthTexture = obj(v->depth); s.motionTexture = m; s.outputTexture = obj(v->out); s.motionVectorScaleX = m.width; s.motionVectorScaleY = m.height; s.deltaTime = v->ms / 1000; s.nearPlane = v->near; s.farPlane = 100000; s.fieldOfView = v->angle * 57.29578f; s.aspectRatio = (float)c.width / c.height; s.jitterOffsetX = v->jitter[0]; s.jitterOffsetY = v->jitter[1]; s.shouldResetHistory = v->fresh;
    if (@available(macOS 27.0, *)) { // without them it takes the road that comes out from under a car for a part of the car
        const float *r = v->right, *u = v->up, *a = v->ahead, *e = v->at; float fy = 1 / tanf(v->angle / 2); simd_float4x4 w; for (int i = 0; i < 3; i++) w.columns[i] = simd_make_float4(r[i], u[i], -a[i], 0); w.columns[3] = simd_make_float4(-(r[0] * e[0] + r[1] * e[1] + r[2] * e[2]), -(u[0] * e[0] + u[1] * e[1] + u[2] * e[2]), a[0] * e[0] + a[1] * e[1] + a[2] * e[2], 1);
        s.worldToViewMatrix = w; s.viewToClipMatrix = (simd_float4x4){{ {fy / s.aspectRatio, 0, 0, 0}, {0, fy, 0, 0}, {0, 0, 0, -1}, {0, 0, v->near, 0} }};
    }
    s.fence = F; [s encodeToCommandBuffer:C];
} }
