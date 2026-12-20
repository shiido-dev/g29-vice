from ctypes import *
from pathlib import Path

lib=CDLL(str(Path(__file__).resolve().parents[1] / "build/test_model.dll"))
step=lib.step
step.argtypes=[c_void_p]+[c_int]*6
step.restype=c_uint64
lib.state_size.restype=c_size_t
state=(c_uint64*((lib.state_size()+7)//8))()
def drive(g,clutch=32767,speed=0,gas=32767,brake=0,dt=40):
    x=step(state,gas,brake,clutch,1<<(g-1) if g else 0,speed,dt)
    return (x>>16&65535,x&65535,x>>32&255,x>>40)
assert drive(0)==(0,0,0,0)
assert drive(1)==(0,0,0,1)
assert drive(1,-32768)==(0,0,1,0)
assert 0<drive(1,0)[0]<32767
assert drive(1)==(32767,0,1,0)
assert drive(1,speed=450)[0]==0
assert drive(7,-32768,300)==(0,0,7,0)
assert drive(1,-32768,800)==(0,0,1,0)
for g,km in enumerate((0,30,60,90,120,150),1):
    assert drive(g,-32768,km*10)==(0,0,g,0)
    demand=drive(g,32767,km*10)
    assert 0<demand[0]<=32767 and demand[1:]==(0,g,0)
    assert drive(0)==(0,0,0,0)
assert drive(7,-32768)==(0,0,7,0)
assert drive(7)==(0,32767,7,0)
assert drive(7,speed=-50,brake=15000)==(15000,0,7,0)
assert drive(0,speed=200,brake=26000)==(0,26000,0,0)
assert drive(0,brake=26000)==(0,0,0,0)
print('Shift gate, clutch progression, high-speed changes, 1-6, reverse, brake and neutral OK')

# New regression tests
def reset():
    memset(state,0,sizeof(state))
def rpm():
    return lib.rpm(state)

for dt in (10,20,40,50,100):
    reset()
    drive(1,-32768,gas=0,dt=dt)
    for _ in range(600//dt):
        drive(1,gas=0,dt=dt)
    assert rpm()==-1, dt
    assert drive(1)[0]==0
    assert drive(1,speed=10,brake=5000)[1]==5000
    lib.lost(state)
    assert rpm()==-1
    for _ in range(50):
        drive(1,-32768,gas=14000,dt=dt)
    assert rpm()==-1
    for _ in range(400//dt-1):
        drive(1,-32768,gas=0,dt=dt)
    assert rpm()==-1
    drive(1,-32768,gas=0,dt=dt)
    assert rpm()==850

for g in range(1,8):
    reset()
    for _ in range(30):
        assert drive(g,-32768)[0:2]==(0,0)
    assert rpm()>6000
    for clutch in [-25000,-15000,-8000,0,8000,16000,25000,32767]:
        out=drive(g,clutch)
    assert out[1 if g==7 else 0]>0 and out[2]==g and rpm()>0, (g,out,rpm())
    for _ in range(40):
        drive(g,speed=0,gas=0)
    assert rpm()==-1

reset()
for _ in range(80):
    drive(0,gas=0)
assert rpm()==850
drive(2,-32768,gas=0)
for _ in range(50):
    drive(2,speed=300,gas=0)
assert rpm()>850
for _ in range(50):
    drive(2,speed=0,gas=0,brake=20000)
assert rpm()==-1
reset()
drive(6,-32768,gas=0)
for _ in range(40):
    drive(6,gas=4000)
assert rpm()==-1
reset()
drive(1,-32768,gas=0)
for _ in range(60):
    drive(1,-32768,gas=0,brake=30000)
assert rpm()==850

reset()
page=lib.page
page.argtypes=[c_void_p,c_uint,c_ubyte,c_uint,c_uint]
assert page(state,0x22,0x51,4,100)==-1
assert page(state,0,0,4,140)==0
assert page(state,0,0,0,180)==0
assert page(state,0,0,4,200)==-1
assert page(state,0x22,0,4,220)==0
assert page(state,0,0,0,260)==0
assert page(state,0x63,0,0,400)==-1
assert page(state,0xbd,0,0,520)==-1
assert page(state,0,0x51,0,620)==-1
assert page(state,0x21,0,0,650)==1
assert page(state,0xbb,0,0,750)==1
print('Stall timing, restart, starts in all gears, brake, signal loss and page keys OK')


def flags():
    return lib.flags(state)

# A pressed clutch allows free revving without sending either trigger.
for dt in (10,20,40,50,100):
    reset()
    readings=[]
    for _ in range(2400//dt):
        assert drive(1,-32768,0,dt=dt)[:2]==(0,0)
        if flags()&1:
            readings.append((rpm(),flags()))
    assert max(x[0] for x in readings)==6800
    assert 6300<=min(x[0] for x in readings)<6500
    assert sum(bool(a[1]&2) != bool(b[1]&2) for a,b in zip(readings,readings[1:])) >= 10
    assert any(not f&2 for r,f in readings)
    drive(1,-32768,gas=0)
    assert flags()==0
    for _ in range(45):
        drive(0,gas=32767)
    assert flags()&1
    lib.lost(state)
    assert flags()==0

limits=[450,820,1250,1730,2250,2900,320]
for gear,limit in enumerate(limits,1):
    sign=-1 if gear==7 else 1
    reset()
    drive(gear,-32768)
    for _ in range(40):
        out=drive(gear,speed=sign*(limit-20))
    assert out[1 if gear==7 else 0]>0
    for _ in range(20):
        assert drive(gear,speed=sign*limit)[:2]==(0,0)
        assert flags()&1
    out=drive(gear,speed=sign*(limit+100))
    assert flags()&4 and out[0 if gear==7 else 1]>0 and out[3]==3
    out=drive(gear,speed=sign*(limit+100),clutch=-32768,gas=0)
    assert out[:2]==(0,0) and not flags()
    out=drive(gear,speed=sign*(limit-100))
    assert out[1 if gear==7 else 0]>0

reset()
def settle(gear,speed):
    drive(gear,-32768,speed)
    for _ in range(40):
        out=drive(gear,speed=speed)
    return rpm(),out
before,out=settle(6,1200)
after,out=settle(2,1200)
assert out[0]==0 and out[1]>0 and out[2]==2 and after>before and flags()&4
assert drive(2,speed=1200,brake=30000)[1]==30000
assert drive(0,speed=1200)[:2]==(0,0)
samples=[settle(i,420) for i in range(1,7)]
rpms=[sample[0] for sample in samples]
torques=[sample[1][0] for sample in samples]
assert all(a>b for a,b in zip(torques,torques[1:])),torques
assert all(a>b for a,b in zip(rpms,rpms[1:])),rpms
assert drive(7,-32768,420)[:2]==(0,0)
assert drive(7,32767,420)[3]==2
assert drive(7,32767,0)[1]>0
print("Free and loaded limiter, overrun, downshifts, clutch isolation and RPM by gear OK",rpms)
