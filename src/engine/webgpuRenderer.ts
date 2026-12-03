// webgpuRenderer.ts — Presentador WebGPU pixel-art por GPU con muestreo nearest-neighbor
// y selección automática hacia Canvas 2D cuando el navegador no dispone de adaptador WebGPU.

export type RendererBackendKind = 'webgpu' | 'canvas2d';

/** Shader WGSL minimalista de triángulo completo para presentar el framebuffer RGBA de WASM sin suavizado. */
export const WEBGPU_PRESENT_WGSL = /* wgsl */ `
struct VsOut {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {
  var positions = array<vec2f, 3>(
    vec2f(-1.0, -1.0),
    vec2f( 3.0, -1.0),
    vec2f(-1.0,  3.0)
  );
  let p = positions[vid];
  var out: VsOut;
  out.pos = vec4f(p, 0.0, 1.0);
  out.uv = vec2f((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return out;
}

@group(0) @binding(0) var fb_sampler: sampler;
@group(0) @binding(1) var fb_texture: texture_2d<f32>;

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4f {
  return textureSample(fb_texture, fb_sampler, in.uv);
}
`;

/** Selecciona el backend de renderizado según la disponibilidad real de WebGPU en el dispositivo. */
export function selectRendererKind(
  hasGpu: boolean,
  hasAdapter: boolean,
  hasDevice: boolean
): RendererBackendKind {
  return hasGpu && hasAdapter && hasDevice ? 'webgpu' : 'canvas2d';
}

interface GpuTextureLike {
  createView(): unknown;
  destroy(): void;
}

interface GpuDeviceLike {
  createShaderModule(desc: { code: string }): unknown;
  createSampler(desc: { magFilter: 'nearest'; minFilter: 'nearest' }): unknown;
  createTexture(desc: {
    size: { width: number; height: number; depthOrArrayLayers: number };
    format: string;
    usage: number;
  }): GpuTextureLike;
  createRenderPipeline(desc: unknown): { getBindGroupLayout(index: number): unknown };
  createBindGroup(desc: {
    layout: unknown;
    entries: Array<{ binding: number; resource: unknown }>;
  }): unknown;
  createCommandEncoder(): {
    beginRenderPass(desc: unknown): {
      setPipeline(p: unknown): void;
      setBindGroup(index: number, bg: unknown): void;
      draw(vertexCount: number): void;
      end(): void;
    };
    finish(): unknown;
  };
  queue: {
    writeTexture(
      destination: { texture: GpuTextureLike },
      data: ArrayBufferView,
      dataLayout: { bytesPerRow: number; rowsPerImage: number },
      size: { width: number; height: number; depthOrArrayLayers: number }
    ): void;
    submit(commandBuffers: unknown[]): void;
  };
  destroy?: () => void;
}

interface GpuCanvasContextLike {
  configure(desc: { device: GpuDeviceLike; format: string; alphaMode: 'opaque' }): void;
  getCurrentTexture(): GpuTextureLike;
  unconfigure?: () => void;
}

interface NavigatorGpuLike {
  requestAdapter(): Promise<{ requestDevice(): Promise<GpuDeviceLike | null> } | null>;
  getPreferredCanvasFormat(): string;
}

export interface WebGpuPresenter {
  kind: 'webgpu';
  present(rgbaView: Uint8Array | Uint8ClampedArray, width: number, height: number): void;
  destroy(): void;
}

/**
 * Inicializa el presentador WebGPU sobre el `<canvas>` antes de solicitar ningún contexto 2D.
 * Si WebGPU no está soportado o falla el adaptador, retorna `null` limpiamente para usar Canvas2D.
 */
export async function createWebGpuPresenter(
  canvas: HTMLCanvasElement
): Promise<WebGpuPresenter | null> {
  if (typeof navigator === 'undefined') return null;
  const gpu = (navigator as unknown as { gpu?: NavigatorGpuLike }).gpu;
  if (!gpu || typeof gpu.requestAdapter !== 'function') return null;

  try {
    const adapter = await gpu.requestAdapter();
    if (!adapter) return null;

    const device = await adapter.requestDevice();
    if (!device) return null;

    const ctx = canvas.getContext('webgpu') as unknown as GpuCanvasContextLike | null;
    if (!ctx) return null;

    const format =
      typeof gpu.getPreferredCanvasFormat === 'function'
        ? gpu.getPreferredCanvasFormat()
        : 'bgra8unorm';

    ctx.configure({
      device,
      format,
      alphaMode: 'opaque',
    });

    const shaderModule = device.createShaderModule({ code: WEBGPU_PRESENT_WGSL });
    const sampler = device.createSampler({ magFilter: 'nearest', minFilter: 'nearest' });
    const pipeline = device.createRenderPipeline({
      layout: 'auto',
      vertex: {
        module: shaderModule,
        entryPoint: 'vs_main',
      },
      fragment: {
        module: shaderModule,
        entryPoint: 'fs_main',
        targets: [{ format }],
      },
      primitive: {
        topology: 'triangle-list',
      },
    });

    const usageConst = (globalThis as { GPUTextureUsage?: { TEXTURE_BINDING: number; COPY_DST: number } })
      .GPUTextureUsage;
    const texUsage = (usageConst?.TEXTURE_BINDING ?? 0x04) | (usageConst?.COPY_DST ?? 0x02);

    let texW = 0;
    let texH = 0;
    let fbTexture: GpuTextureLike | null = null;
    let bindGroup: unknown = null;

    const ensureTexture = (w: number, h: number) => {
      if (fbTexture && texW === w && texH === h) return;
      fbTexture?.destroy();
      texW = w;
      texH = h;
      fbTexture = device.createTexture({
        size: { width: w, height: h, depthOrArrayLayers: 1 },
        format: 'rgba8unorm',
        usage: texUsage,
      });
      bindGroup = device.createBindGroup({
        layout: pipeline.getBindGroupLayout(0),
        entries: [
          { binding: 0, resource: sampler },
          { binding: 1, resource: fbTexture.createView() },
        ],
      });
    };

    return {
      kind: 'webgpu',
      present(rgbaView: Uint8Array | Uint8ClampedArray, width: number, height: number) {
        if (width <= 0 || height <= 0 || rgbaView.length !== width * height * 4) return;
        ensureTexture(width, height);
        if (!fbTexture || !bindGroup) return;

        const uploadView = new Uint8Array(rgbaView.buffer, rgbaView.byteOffset, rgbaView.byteLength);
        device.queue.writeTexture(
          { texture: fbTexture },
          uploadView,
          { bytesPerRow: width * 4, rowsPerImage: height },
          { width, height, depthOrArrayLayers: 1 }
        );

        const encoder = device.createCommandEncoder();
        const pass = encoder.beginRenderPass({
          colorAttachments: [
            {
              view: ctx.getCurrentTexture().createView(),
              clearValue: { r: 0.05, g: 0.07, b: 0.07, a: 1.0 },
              loadOp: 'clear',
              storeOp: 'store',
            },
          ],
        });
        pass.setPipeline(pipeline);
        pass.setBindGroup(0, bindGroup);
        pass.draw(3);
        pass.end();
        device.queue.submit([encoder.finish()]);
      },
      destroy() {
        fbTexture?.destroy();
        fbTexture = null;
        bindGroup = null;
        ctx.unconfigure?.();
        device.destroy?.();
      },
    };
  } catch {
    return null;
  }
}
