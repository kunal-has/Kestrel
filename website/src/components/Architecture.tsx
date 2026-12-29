export function Architecture() {
  return (
    <section
      id="architecture"
      className="relative border-b border-[#EAE6DC]/12 bg-[#121211]"
    >
      <div className="mx-auto grid max-w-[1440px] grid-cols-1 divide-y divide-[#EAE6DC]/12 lg:grid-cols-12 lg:divide-x lg:divide-y-0">
        {/* Left: Title + 01 / 02 cards */}
        <div className="flex flex-col justify-between divide-y divide-[#EAE6DC]/12 lg:col-span-5">
          <div className="p-6 sm:p-8 lg:p-10">
            <span className="font-mono-tech text-[9.5px] uppercase tracking-[0.22em] text-[#847F76]">
              DIRECT ACPI · WMI · HID · NVAPI
            </span>
            <h2 className="mt-2 font-display text-4xl uppercase leading-none text-[#EAE6DC] sm:text-5xl">
              Architecture
            </h2>
            <p className="mt-4 font-mono-tech text-[11px] leading-[1.75] text-[#847F76]">
              Written in Rust + DirectX 12. No Electron, no WebView2, no .NET, and no telemetry.
            </p>
          </div>

          <div className="grid flex-1 grid-cols-1 divide-y divide-[#EAE6DC]/12 sm:grid-cols-2 sm:divide-x sm:divide-y-0">
            <div className="flex flex-col justify-between p-6 sm:p-8">
              <span className="font-display text-2xl text-[#EAE6DC]/80">01</span>
              <div className="mt-6">
                <h3 className="font-mono-tech text-[11px] font-medium uppercase tracking-[0.16em] text-[#EAE6DC]">
                  Thermal &amp; Fan Curves
                </h3>
                <p className="mt-3 font-mono-tech text-[11px] leading-[1.75] text-[#847F76]">
                  Writes to Lenovo&apos;s 10-step EC fan table and syncs with{' '}
                  <span className="text-[#EAE6DC]/85">Fn + Q</span>. Restores BIOS fans on exit or
                  sleep.
                </p>
              </div>
            </div>

            <div className="flex flex-col justify-between p-6 sm:p-8">
              <span className="font-display text-2xl text-[#EAE6DC]/80">02</span>
              <div className="mt-6">
                <h3 className="font-mono-tech text-[11px] font-medium uppercase tracking-[0.16em] text-[#EAE6DC]">
                  Native GPU Tuning
                </h3>
                <p className="mt-3 font-mono-tech text-[11px] leading-[1.75] text-[#847F76]">
                  Native <span className="text-[#EAE6DC]/85">NVAPI + NVML</span> core/VRAM offsets,
                  temp limits, and clock caps. Keeps sleeping dGPUs in D3cold on battery.
                </p>
              </div>
            </div>
          </div>
        </div>

        {/* Right: Full uncropped Kestrel UI preview */}
        <div className="flex flex-col justify-between bg-[#151513] p-6 sm:p-8 lg:col-span-7 lg:p-10">
          <div className="flex items-center justify-between font-mono-tech text-[9.5px] uppercase tracking-[0.2em] text-[#847F76]">
            <span>KESTREL UI</span>
            <span>D3COLD SAFE</span>
          </div>

          <div className="my-5 overflow-hidden border border-[#EAE6DC]/15 bg-[#0A0A09]">
            <img
              src="./screenshots/overview.png"
              alt="Kestrel Overview screenshot"
              width={1575}
              height={985}
              className="block h-auto w-full"
            />
          </div>

          <div className="flex items-center justify-between font-mono-tech text-[9.5px] uppercase tracking-[0.18em] text-[#847F76]">
            <span>10–15 MB IDLE RAM</span>
            <span>0.0% IDLE RGB CPU</span>
          </div>
        </div>
      </div>
    </section>
  );
}
