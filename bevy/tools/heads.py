"""Original parametric heads. Coordinates in mm, relative to eye level."""
from dataclasses import dataclass
import numpy as np
from PIL import Image
from fibers import unit


@dataclass(frozen=True)
class Portrait:
    skull: float
    jaw: float
    chin: float
    spacing: float
    tilt: float
    nose: float
    bridge: float
    mouth: float
    smile: float
    cheek: float
    skin: str
    iris: str
    hair: str
    style: str
    part: float
    age: int


# Skull and jaw radii, chin projection, half interocular distance, canthal
# tilt, nasal projection and breadth, lip width, expression and cheek volume.
CAST = {
    'f001': Portrait(72,53,2,31,1,22,9,24,1,3,'daa17e','566862','a37745','pony',.32,33),
    'f002': Portrait(74,56,4,32,0,24,10,25,2,2,'d39a74','685036','49362e','bun',-.18,44),
    'f003': Portrait(76,54,0,33,2,18,11,26,1,5,'cb906e','392c29','211b20','bob',.52,29),
    'f005': Portrait(71,58,4,30,1,23,9,22,0,1,'d69b7d','577067','372827','bob',-.48,36),
    'f007': Portrait(75,57,1,32,1,21,10,24,2,4,'dcaa89','53676b','5e4031','pony',-.52,32),
    'f008': Portrait(73,50,3,31,1,20,9,24,1,3,'cb9778','654737','35262a','long',.46,27),
    'f011': Portrait(72,55,0,32,2,17,11,26,2,5,'c78e66','48372a','251c19','bun',.29,38),
    'f012': Portrait(76,56,2,33,0,21,10,23,0,2,'c38b65','423323','281b1c','fringe',-.21,31),
    'f019': Portrait(71,58,1,31,1,23,9,25,2,2,'e1ad88','587478','bd9058','crop',.57,42),
    'f018': Portrait(76,54,5,32,-1,24,10,26,1,4,'c58a69','54392e','634339','waves',-.32,40),
    'f006': Portrait(70,54,-1,30,1,20,10,22,2,3,'dfa78a','5f736e','855833','bun',-.36,27),
    'm002': Portrait(76,61,4,32,1,26,10,25,1,2,'cd9271','4a605e','402a20','sweep',.43,35),
    'm003': Portrait(74,63,6,31,0,24,9,26,0,1,'d29c7c','674732','543726','crop',-.57,39),
    'm006': Portrait(79,65,6,34,0,25,13,28,2,4,'70432d','30201b','211918','curl',.06,32),
    'm009': Portrait(77,60,3,31,-1,22,10,25,1,2,'c49071','515e5e','49372d','fade',-.32,53),
    'm011': Portrait(75,57,0,32,0,23,10,24,-1,2,'d9a17c','497272','745343','curl',.21,36),
    'm013': Portrait(78,64,2,34,1,24,11,25,0,3,'c89270','61472e','573c2b','crest',-.26,33),
    'm014': Portrait(78,62,4,32,1,27,9,26,2,3,'d39b74','526574','77533b','crest',.36,29),
    'm017': Portrait(73,56,0,31,2,19,12,27,1,4,'b78060','47362a','241b18','parted',.42,40),
    'm024': Portrait(77,60,1,33,1,18,13,26,2,4,'bc825a','422d22','1e1918','sweep',-.55,28),
    'm001': Portrait(75,62,3,32,-1,22,10,24,1,1,'ce9675','516b74','654835','recede',.48,45),
    'm007': Portrait(80,63,4,34,0,20,14,29,2,5,'70442f','2f241f','1c1715','buzz',.11,37),
    'm010': Portrait(74,60,2,30,-1,27,10,24,0,1,'d69c79','57675d','99755a','bald',.36,55),
    'm012': Portrait(78,58,3,33,-1,24,11,25,1,2,'d7a180','59675e','a29383','bald',-.35,61),
    'm019': Portrait(76,62,5,32,1,24,10,26,0,2,'dcab87','556f77','ae8956','crop',-.46,32),
    'm022': Portrait(74,59,0,32,1,20,12,24,2,2,'aa6b46','422c21','261c19','cap',.1,34),
    'm023': Portrait(80,64,4,34,0,25,13,28,1,5,'673c2c','30201c','211917','hood',-.12,33),
    'm027': Portrait(75,58,0,31,1,21,9,24,0,1,'cf9571','544331','593829','parted',-.37,39),
    'f170': Portrait(73,55,2,31,1,20,9,23,1,2,'d6a17e','504338','513328','patrol',.26,35),
    'm171': Portrait(77,65,5,32,0,23,11,25,0,1,'ca906d','53686c','523727','officer',-.3,45),
}


def bell(x, width):
    return np.exp(-(x/width)**2)


def sat(x):
    return np.clip(x,0,1)


def rgb(hexcode):
    return np.array(list(bytes.fromhex(hexcode)),dtype='f4')


def mix(a,b,t):
    return a+(b-a)*sat(t)[...,None]


def cranium(c, a, y):
    # The first rows tuck beneath the mandible. Back of the skull slopes
    # upwards from the jaw into the occipital region.
    heights = [-115,-112,-108,-101,-90,-76,-59,-40,-20,0,20,42,61,77,90,99,103,104]
    w = np.interp(y,heights,[1,20,32,42,c.jaw,c.jaw+6,c.skull-8,c.skull-4,
                      c.skull-1,c.skull,c.skull,c.skull-1,c.skull-7,
                      c.skull-17,c.skull-31,c.skull-48,13,1])
    f = np.interp(y,heights,[0,51,70+c.chin,79+c.chin,80+c.chin,80,83,85,
                             86,85,90,88,82,69,51,30,14,1])
    b = np.interp(y,heights,[0,18,29,42,57,70,83,94,102,106,108,105,96,81,59,35,17,1])
    cosine = np.cos(a)
    x = w*np.sin(a)
    z = np.where(cosine>0,f*cosine*(1+.18*np.sin(a)**2),b*cosine)
    level = y+sat((-y-25)/82)*(1-cosine)*sat((y+115)/24)*15
    return x,level,z


def landmarks(c,x,y):
    s = abs(x)
    eye = s-c.spacing
    line = y-c.tilt*eye/14
    mouth = y+63-c.smile*(x/c.mouth)**2
    bow = 4+1.8*bell(s-5,3)-1.1*bell(s,2)
    brow = y-18-2.7*bell(eye-5,12)+.006*eye**2
    return s,eye,line,mouth,bow,brow


def face(c,a,y):
    x,level,z = cranium(c,a,y)
    s,e,l,m,b,r = landmarks(c,x,y)
    g = bell
    dz = (4+c.cheek)*g(s-38,20)*g(y+21,17)
    dz += 4*g(r,8)*g(e,22)-6*g(l,10)*g(e,19)
    dz += 4*g(e,12)*g(l,5)
    dz += (c.nose*.56)*g(x,c.bridge*.74)*g(y+17,22)
    dz += (c.nose*.81)*g(x,c.bridge*.84)*g(y+32,8)
    dz += 8*g(s-c.bridge,5.7)*g(y+36,5.8)
    dz -= 3*g(s-8,3)*g(y+39,2)
    dz += 4*g(x,24)*g(m,16)-1.3*g(x,2)*g(y+49,6)
    dz += (2.5*g(m-b*.6,3.4)+3.1*g(m+3.8,3.4)-1.7*g(m,1.3))*g(x,c.mouth*.87)
    dz -= 2.1*g(m+12,4)*g(x,16)
    return x,level,z+sat(np.cos(a)*3)*dz


def image(values):
    return Image.fromarray(np.clip(values,0,255).astype('u1')).convert('RGBA')


def angles(u):
    return np.interp(u,[0,.16,.84,1],[-np.pi,-1.14,1.14,np.pi])


def complexion(c,seed):
    u,v = np.meshgrid((np.arange(512)+.5)/512,(np.arange(512)+.5)/512)
    y = 104-v*219
    a = angles(u)
    x,_,_ = cranium(c,a,y)
    s,e,l,m,b,r = landmarks(c,x,y)
    rng = np.random.default_rng(seed)
    grain = rng.standard_normal(x.shape)
    g = bell
    base = rgb(c.skin)
    skin = base + grain[...,None]*3.2
    skin += (g(s-42,20)*g(y+26,18)+g(x,14)*g(y+32,11))[...,None]*[11,-7,-5]
    skin *= (1-.21*g(e,21)*g(l,12)-.12*g(m+12,4)*g(s,19)
             -.12*g(s-14,4)*g(y+38,6)-.12*g(y+42,3)*g(x,14))[...,None]
    skin = mix(skin,base*[.43,.31,.26],g(r,2.2)*g(e,19))
    brows = sat((2.35-.045*e-abs(r+.38*grain))*1.7)*sat((21-abs(e))/5)
    skin = mix(skin,rgb(c.hair)*.63,brows*.74)
    # The mouth corners follow the individual smile curvature.
    lip = sat(1-(s/c.mouth)**2)
    skin = mix(skin,base*[.94,.62,.72],sat((np.where(m>0,b,6)*lip-abs(m)+.45)*1.5))
    skin = mix(skin,base*[.27,.18,.22],g(m+.4*g(s,3),.82)*sat(lip*6))
    skin = mix(skin,base*.19,g(s-8,3.6)*g(y+38.7,1.85))
    # Socket shadows, wet lash line and almond-shaped palpebral opening.
    lid = sat(1-(e/14.4)**2)**.72
    upper,lower = 5.5*lid,-3.7*lid
    skin *= (1-.19*g(l-upper-3,1.1)*lid-.1*g(l-lower+3,1.4)*lid)[...,None]
    opening = sat((upper-l+.4)*1.6)*sat((l-lower+.45)*1.6)*sat(lid*8)
    pupil = np.hypot(e,l-1.2)
    iris = rgb(c.iris)*(1+.21*np.sin(47*np.arctan2(l-1.2,e))+.09*grain)[...,None]
    iris *= (1-.58*g(pupil-5.4,.8))[...,None]
    white = (1-.23*(e/15)**2)[...,None]*[183,169,158]
    eye = mix(white,iris,sat(6.7-pupil))
    eye = mix(eye,np.array([13,10,9]),sat((3.55-pupil)*1.8))
    eye *= (1-.42*g(l-upper,3))[...,None]
    eye = mix(eye,np.array([245,243,239]),g(e+np.sign(x)*2,1.1)*g(l-3,1))
    skin = mix(skin,eye,opening)
    skin = mix(skin,base*.17,g(l-upper,.87)*sat(lid*5))
    skin = mix(skin,base*.52,g(l-lower,.65)*sat(lid*4))
    skin = mix(base+grain[...,None]*2.5,skin,sat(3*np.cos(a)))
    skin *= (.84+.16*sat((y+109)/20))[...,None]
    rough = 169+grain*5-26*g(x,15)*g(y+19,26)
    rough -= 94*opening*sat(3*np.cos(a))
    return image(skin), image(np.stack([np.full_like(x,255),rough,np.full_like(x,255)],axis=2))


def grid(nx,ny):
    return np.meshgrid(np.linspace(0,1,nx+1),np.linspace(0,1,ny+1))


class Surface:
    def __init__(self,male,joints):
        self.origin = np.array([0,1683,32] if male else [0,1613,-35])
        self.joints = joints
        self.parts = []
        self.count = 0

    def add(self,xyz,uv,neck=None,reverse=False):
        pos = np.stack(xyz,axis=-1)
        rows,cols = pos.shape[:2]
        dy,dx = np.gradient(pos,axis=(0,1))
        normal = unit(np.cross(dx,dy))
        normal[:,0] = normal[:,-1] = unit(normal[:,0]+normal[:,-1])
        i = np.arange(rows*cols).reshape(rows,cols)[:-1,:-1].ravel()
        tri = np.stack([i,i+1,i+cols,i+1,i+cols+1,i+cols],axis=1).reshape(-1,3)
        if reverse:
            normal = -normal
            tri = tri[:,::-1]
        p = (pos.reshape(-1,3)+self.origin)*.001
        j = np.tile([*self.joints,0],(len(p),1))
        weights = np.zeros((len(p),4))
        weights[:,0] = 1
        if neck is not None:
            weights[:,0] = sat((neck.ravel()-.59)*3)
            weights[:,2] = sat((.42-neck.ravel())*2.4)
            weights[:,1] = 1-weights[:,0]-weights[:,2]
        self.parts.append((p,normal.reshape(-1,3),np.stack(uv,axis=-1).reshape(-1,2),
                           j,weights,tri+self.count))
        self.count += len(p)

    def pack(self):
        p,n,uv,j,w,tri = [np.vstack(group) for group in zip(*self.parts)]
        return [p.astype('f4'),n.astype('f4'),uv.astype('f4'),j.astype('u2'),w.astype('f4')],tri.astype('<u4').ravel()


def anatomy(c,male,joints):
    mesh = Surface(male,joints)
    u,t = grid(80,54)
    mesh.add(face(c,angles(u),219*t-115),(u,1-t))
    # Neck flares into the collar; transfer the lower rings to the spine.
    u,t = grid(28,9)
    a = 2*np.pi*u
    radius = (47 if male else 40)+23*bell(t,.27)+7*bell(t-1,.28)
    mesh.add((radius*np.sin(a),-218+164*t,
              radius*1.07*np.cos(a)-31+21*t),(.015+.082*u,.84-.45*t),t)
    for sign in [-1,1]:
        u,t = grid(20,12)
        a = np.pi*2*u
        h = (t-.5)*np.pi*.99
        disk = np.cos(h)
        mesh.add((sign*(c.skull-3+9*disk*np.sin(a)),30*np.sin(h)-10,
                  -6+16*disk*np.cos(a)-7*np.sin(h)),(.022+.08*u,.58-.22*t),reverse=sign<0)
    return mesh.pack()


def haircut(c,male,joints):
    mesh = Surface(male,joints)
    style = c.style
    u,t = grid(56,20)
    a = (u-.5)*2*np.pi
    front = sat((np.cos(a)-.32)*1.65)
    volume = {'buzz':2,'recede':5,'crop':10,'curl':19,'crest':21,'sweep':13,
              'bob':15,'fringe':12,'patrol':2,'hood':2,'cap':2,'officer':2}.get(style,8)
    hairline = 57 if style!='fringe' else 11
    hairline += 14 if style=='recede' else 0
    edge = -66+66*sat((np.cos(a)+.85)*1.12)+hairline*front
    edge += 3*np.sin(5*a+c.part*6)+1.3*np.sin(11*a)
    if style=='bald':
        edge += 132*front
    edge = np.minimum(edge,103)
    y = edge+(104-edge)*t
    x,level,z = cranium(c,a,y)
    wave = np.sin(17*a+t*6)+.6*np.sin(29*a+t*8)
    thick = (volume+wave*volume*.12)*(1-.36*bell(a-c.part,.09))
    if style=='curl':
        thick += 4*np.sin(23*a)*np.cos(t*42)
    side = sat((104-y)/29)**.5
    top = sat((y-4)/82)
    lift = thick*top
    if style=='crest':
        lift += 16*front*bell(a,.46)*(1-t)
    if style=='bald':
        lift *= 1-front*2
    mesh.add((x+np.sin(a)*side*thick,level+lift,z+np.cos(a)*side*thick),
             (.01+.98*u,.98-.96*t))
    if style in ('bob','long','waves','fringe'):
        u,t = grid(48,16)
        a = .92+u*(2*np.pi-1.84)
        length = dict(bob=119,long=234,waves=196,fringe=110)[style]
        end = -length+9*np.sin(a*7)+6*np.sin(a*19)
        y = end+(62-end)*t
        wave = (6 if style=='waves' else 2)*np.cos(11*a+t*16)
        rad = c.skull+volume+wave+8*(1-t)-11*t**8
        mesh.add((rad*np.sin(a)+10*c.part*(1-t),y,(rad+18)*np.cos(a)-7-12*(1-t)),
                 (.012+.976*u,.98-.95*t))
    if style in ('pony','bun'):
        u,t = grid(24,14)
        a,h = 2*np.pi*u,(t-.5)*3.12
        pony = style=='pony'
        rad = (29 if pony else 43)*np.cos(h)
        mesh.add((rad*np.sin(a)+9*np.sin(4*t), (104 if pony else 39)*np.sin(h)+(0 if pony else 85),
                  rad*np.cos(a)-(117 if pony else 76)-30*(1-t)),(.05+.90*u,.97-.95*t))
    return mesh.pack()


def strands(c,seed):
    rng = np.random.default_rng(seed)
    u,t = grid(511,255)
    wave = u*2*np.pi+.072*np.sin(4*t+9*u)+.24*c.part*t
    phase = np.mod(wave*512/(2*np.pi),512).astype(int)
    value = 1+.14*np.sin(wave*23)+.08*np.cos(wave*51)+rng.normal(0,.18,512)[phase]
    value *= .80+.21*bell(t-.35,.22)
    return image(rgb(c.hair)*value[...,None])


def generate(name,joints):
    c = CAST[name]
    male = name.startswith('m')
    seed = int(name[1:])+1000*male
    color,orm = complexion(c,seed)
    yield *anatomy(c,male,joints),color,orm
    yield *haircut(c,male,joints),strands(c,seed),None
    if c.style in ("officer","cap"):
        yield headwear(male,joints,c.style=="officer")


def headwear(male,joints,officer):
    # Two hats were fused into the retired head meshes. Rebuild the crown,
    # brim, piping and band with their own UVs; the other uniform has a hat.
    mesh = Surface(male,joints)
    u,t = grid(44,10)
    a = (u-.5)*2*np.pi
    if officer:
        radius = np.interp(t,[0,.33,.76,.84,1],[.93,.98,1.28,1.25,.001])
        h = 31+90*t+13*np.cos(a)*np.sin(np.pi*t)
    else:
        radius = np.sqrt(1-.999*t*t)
        h = 35+87*t
    mesh.add((90*radius*np.sin(a),h,115*radius*np.cos(a)),(u,.72-.70*t))
    u,t = grid(32,6)
    x = (2*u-1)*80
    z = 60+(1-t)*(87-37*(x/80)**2)
    mesh.add((x,36-13*(1-t)-9*(x/80)**2,z),(.1+.8*u,.79+.16*t))
    y,x = np.mgrid[:128,:256]
    value = 36+3*np.cos(6*x)+6*np.cos(2*np.pi*x/42)
    value = np.where(y>95,26,value)
    if officer:
        value = np.where((y>67)&(y<87),20,value)
        value = np.where(abs(y-67)<1.2,126,value)
    return *mesh.pack(),image(value[...,None]*[.92,.98,1.13]),None
