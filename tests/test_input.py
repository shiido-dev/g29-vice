"""Windows x64 checks. Only SDL virtual devices receive synthetic motion."""
import ctypes as c
import os
from pathlib import Path
import mmap
import struct

here = Path(__file__).resolve().parent
backend = here.parent / "build"
floor = .22
mapping = next(line.split("=",1)[1].rstrip('"') for line in
    (here.parent / "package/Jogar-G29-F3.cmd").read_text().splitlines()
    if line.startswith('set "SDL_GAMECONTROLLERCONFIG='))
os.environ['PATH'] = str(backend) + os.pathsep + os.environ['PATH']
os.environ['SDL_GAMECONTROLLERCONFIG'] = mapping
lib = c.CDLL(str(backend / 'SDL3.dll'), winmode=0)
runtime = c.CDLL(str(backend / 'G29SdlRuntime_3_4_22.dll'))
P, I, U, H, S, B = c.c_void_p, c.c_int, c.c_uint, c.c_ushort, c.c_short, c.c_bool

def typed(func, result, *args):
    func.argtypes, func.restype = args, result
    return func

adjust = typed(lib.G29_AdjustSteering,S,S)
assert lib.SDL_GetVersion() == runtime.SDL_GetVersion() == 3004022
prev = -32768
for x in range(-32768,32768):
    y = adjust(x)
    limit = 32768 if x < 0 else 32767
    v = abs(x)/limit
    expected = 0 if v <= .015 else floor + (1-floor) * (v-.015)/.985
    assert abs(abs(y)/limit-expected) <= .50001/limit, (x,y,expected)
    assert prev <= y and x*y >= 0
    prev = y
print('65536 positions OK', [(x,adjust(x)) for x in (-32768,-492,-491,0,421,491,492,3277,16384,32767)])
class Virtual(c.Structure):
    _fields_ = [('version',U),('type',H),('padding',H),('vendor',H),('product',H),
                ('axes',H),('buttons',H),('remaining',H*6),('button_mask',U),
                ('axis_mask',U),('name',c.c_char_p),('callbacks',P*11)]

def verify(product):
    desc = Virtual(c.sizeof(Virtual),1,0,0x046d,product,6,19)
    desc.name = b'G29 input test'
    assert c.sizeof(desc)==136
    device = typed(runtime.SDL_AttachVirtualJoystick,U,P)(c.byref(desc))
    assert device, error()
    ids = typed(lib.SDL_GetGamepads,c.POINTER(U),P)
    count=I()
    devices=ids(c.byref(count))
    assert device in devices[:count.value],error()
    typed(lib.SDL_free,None,P)(devices)
    pad = typed(lib.SDL_OpenGamepad,P,U)(device)
    assert pad and typed(lib.SDL_GamepadConnected,B,P)(pad),error()
    name = typed(lib.SDL_GetGamepadName,c.c_char_p,P)(pad)
    print(name,hex(product))
    is_wheel = product == 0xc24f
    assert (name == b'G29 Driving F3') == is_wheel
    joy = typed(runtime.SDL_GetGamepadJoystick,P,P)(pad)
    change=typed(runtime.SDL_SetJoystickVirtualAxis,B,P,I,S)
    raw=typed(runtime.SDL_GetGamepadAxis,S,P,I)
    read=typed(lib.SDL_GetGamepadAxis,S,P,I)
    for x in (-32768, -12000, -491, 0, 421, 492, 3277, 16384, 32767):
        for axis in range(6):
            assert change(joy,axis,x),error()
        lib.SDL_UpdateGamepads()
        assert raw(pad,0)==x, (x,raw(pad,0))
        assert read(pad,0)==(adjust(x) if is_wheel else x)
        for axis in range(1,6):
            assert raw(pad,axis)==read(pad,axis)
    if is_wheel:
        with mmap.mmap(-1,48,tagname="Local\\G29Panel_%08X" % os.getpid()) as bridge:
            assert struct.unpack_from('<I',bridge)[0]==0x47323902
            assert struct.unpack_from('<I',bridge,4)[0]==22+15*256
            assert struct.unpack_from('<I',bridge,8)[0]==0
            struct.pack_into('<I',bridge,4,65536+22+15*256)
            assert change(joy,0,5000)
            assert change(joy,3,-21998)
            button=typed(runtime.SDL_SetJoystickVirtualButton,B,P,I,B)
            for gear in range(8):
                for b in range(7):
                    assert button(joy,12+b,b+1==gear)
                lib.SDL_UpdateGamepads()
                val = read(pad,0)
                record=struct.unpack('<12i',bridge[:])
                assert record[2]>0 and record[2]%2==0
                assert record[4:9]==(5000,val,raw(pad,5),raw(pad,4),-21998),record
                assert record[9]==(1<<(gear-1) if gear else 0),record
            for comp,center in [(24,15),(18,20),(0,0),(45,100),(22,15)]:
                struct.pack_into('<I',bridge,4,65536+comp+center*256)
                out=read(pad,0)
                expected=round(32767*(comp/100+(1-comp/100)*((5000/32767)-(center/1000))/(1-center/1000)))
                assert out==expected and struct.unpack_from('<i',bridge,20)[0]==out
            now=c.windll.kernel32.GetTickCount() & 0xffffffff
            struct.pack_into('<III',bridge,36,0,12345<<16,now)
            struct.pack_into('<I',bridge,4,(3<<16)+22+15*256)
            assert read(pad,5)==12345 and read(pad,4)==0
            struct.pack_into('<I',bridge,40,24680)
            assert read(pad,5)==0 and read(pad,4)==24680
            struct.pack_into('<I',bridge,44,(now-500)&0xffffffff)
            assert read(pad,5)==read(pad,4)==0
            struct.pack_into('<I',bridge,4,22+15*256)
            assert read(pad,5)==raw(pad,5) and read(pad,4)==raw(pad,4)
            print('Telemetry, live settings, clutch and gears OK')
    typed(lib.SDL_CloseGamepad,None,P)(pad)
    assert typed(runtime.SDL_DetachVirtualJoystick,B,U)(device)
    print('Axes and hotplug OK')

lib.SDL_SetMainReady()
error=typed(lib.SDL_GetError,c.c_char_p)
assert typed(lib.SDL_Init,B,U)(0x2000),error()
try:
    verify(0xc24f)
    verify(0x1234)
finally:
    lib.SDL_Quit()
