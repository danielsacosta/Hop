/* Exe del corpus de hop-scan (spec 9.1, 13.2). No hace nada útil: solo importa las DLL que cada
 * juego de prueba declara con -DCON_<X>, para que la tabla de imports sea la de un juego real. */
#include <windows.h>
#define USA(dll, fn) __declspec(dllimport) void __stdcall fn(void);
#ifdef CON_D3D9
USA(d3d9, Direct3DCreate9)
#endif
#ifdef CON_D3D11
USA(d3d11, D3D11CreateDevice)
USA(dxgi, CreateDXGIFactory1)
#endif
#ifdef CON_D3D12
USA(d3d12, D3D12CreateDevice)
USA(dxgi, CreateDXGIFactory2)
#endif
#ifdef CON_XINPUT13
USA(xinput1_3, XInputGetState)
#endif
#ifdef CON_XINPUT14
USA(xinput1_4, XInputGetState)
#endif
#ifdef CON_XAUDIO29
USA(xaudio2_9, XAudio2Create)
#endif
#ifdef CON_DSOUND
USA(dsound, DirectSoundCreate8)
#endif
#ifdef CON_DINPUT8
USA(dinput8, DirectInput8Create)
#endif
#ifdef CON_STEAM
USA(steam_api, SteamAPI_Init)
#endif
#ifdef CON_VCRUN
USA(vcruntime140, __std_terminate)
#endif
#ifdef CON_MF
USA(mfplat, MFStartup)
#endif
int main(void) {
#ifdef CON_D3D9
    Direct3DCreate9();
#endif
#ifdef CON_D3D11
    D3D11CreateDevice(); CreateDXGIFactory1();
#endif
#ifdef CON_D3D12
    D3D12CreateDevice(); CreateDXGIFactory2();
#endif
#ifdef CON_XINPUT13
    XInputGetState();
#endif
#ifdef CON_XINPUT14
    XInputGetState();
#endif
#ifdef CON_XAUDIO29
    XAudio2Create();
#endif
#ifdef CON_DSOUND
    DirectSoundCreate8();
#endif
#ifdef CON_DINPUT8
    DirectInput8Create();
#endif
#ifdef CON_STEAM
    SteamAPI_Init();
#endif
#ifdef CON_VCRUN
    __std_terminate();
#endif
#ifdef CON_MF
    MFStartup();
#endif
#ifdef CON_RAWINPUT
    RegisterRawInputDevices(NULL, 0, sizeof(RAWINPUTDEVICE));
#endif
    return 0;
}
