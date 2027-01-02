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


# Resting poses in mm: corner lift, left/right bias, lip separation,
# eyelid opening adjustment, raised brow, horizontal and vertical gaze.
POSES = {
    'f001': (4.8, .8, .7, .1, .9, .4, .0),
    'f002': (7.2,-.7,2.6,-.4, .4,-.4, .2),
    'f003': (3.4,-1.3,.2, .3,-.8, .7,-.1),
    'f005': (1.2, .6, .8, .7,1.4,-.3, .4),
    'f007': (6.3, .9,1.3,-.3, .2, .4,-.2),
    'f008': (4.3,-.9, .5, .4,-.6,-.6, .3),
    'f011': (7.8, .5,3.5, .0, .5,-.2, .1),
    'f012': (2.3, .6, .3, .6,-.4, .2, .2),
    'f019': (5.7,-.4,1.1, .2, .6, .3, .0),
    'f018': (2.9,-.8, .5,-.2,1.1,-.7, .5),
    'f006': (6.7, .7,2.2,-.1,-.4, .5, .2),
    'm002': (3.9,1.1, .4, .3, .9,-.5,-.1),
    'm003': (1.5,-.7, .0, .1,-.9, .7, .1),
    'm006': (7.6, .8,3.1,-.2, .5, .1, .1),
    'm009': (3.7,-1.3,.4, .2,1.3,-.5, .2),
    'm011': ( .8, .5,1.4, .4, .2, .8, .0),
    'm013': (2.8,-1.2,.1,-.2,-.4,-.6,-.3),
    'm014': (7.4, .4,3.7,-.5, .6,-.3, .1),
    'm017': (4.4, .8, .6,-.1, .9, .5, .1),
    'm024': (6.1,-1.,1.7, .1,-.4,-.4, .2),
    'm001': (4.9, .3, .8, .4, .1, .6, .2),
    'm007': (6.9, .9,2.4,-.4,1.1,-.6, .1),
    'm010': (2.2,-.8, .0,-.3,-.3, .4, .3),
    'm012': (4.1, .8, .7, .3, .2, .0,-.1),
    'm019': (1.9,1.2, .2,-.1,-.7,-.7, .1),
    'm022': (6.5,-.6,1.8, .3, .7, .6, .0),
    'm023': (3.8,-1., .4, .1, .9,-.2,-.2),
    'm027': (1.7, .8, .9, .4,-.6, .2, .0),
    'f170': (2.6, .4, .2, .5, .3, .0, .1),
    'm171': (1.1,-.4, .0, .2, .6, .1, .1),
}
EXPRESSION = {c: POSES[name] for name,c in CAST.items()}


def bell(x, width):
    return np.exp(-(x/width)**2)


def sat(x):
    return np.clip(x,0,1)


def rgb(hexcode):
    return np.array(list(bytes.fromhex(hexcode)),dtype='f4')


def mix(a,b,t):
    return a+(b-a)*sat(t)[...,None]


def profile(y, heights, values):
    """Monotone cubic sections with a common tangent at each landmark."""
    x = np.asarray(heights, dtype=float)
    v = np.asarray(values, dtype=float)
    span = np.diff(x)
    slope = np.diff(v)/span
    left, right = slope[:-1], slope[1:]
    # Flat areas and changes of direction have a horizontal tangent.
    mid = np.divide(2*left*right, left+right,
                    where=left*right > 0, out=np.zeros_like(left))
    tangent = np.r_[slope[0], mid, slope[-1]]
    # Evaluate once per section, then sample this fine table for the
    # vertices, skin atlas and normal map in the same coordinate system.
    t = np.arange(32)[None, :]/32
    start = v[:-1, None]
    end = v[1:, None]
    curve = start + (end-start)*t*t*(3-2*t)
    curve += span[:, None]*t*(1-t)*(
        (1-t)*tangent[:-1, None] - t*tangent[1:, None])
    samples = x[:-1, None] + span[:, None]*t
    return np.interp(y, np.r_[samples.ravel(), x[-1]], np.r_[curve.ravel(), v[-1]])


def cranium(c, a, y):
    # The first rows tuck beneath the mandible. Back of the skull slopes
    # upwards from the jaw into the occipital region.
    heights = [-115,-112,-108,-101,-90,-76,-59,-40,-20,0,20,42,61,77,90,99,103,104]
    w = profile(y,heights,[1,15,24,32+c.chin*.4,c.jaw-9,c.jaw,
                      .57*c.jaw+.43*c.skull-1,c.skull-6,
                      c.skull-1,c.skull,c.skull,c.skull-1,c.skull-7,
                      c.skull-17,c.skull-31,c.skull-48,13,1])
    f = profile(y,heights,[0,51,70+c.chin,79+c.chin,80+c.chin,80,83,85,
                             86,85,90,88,82,69,51,30,14,1])
    b = profile(y,heights,[0,18,29,42,57,70,83,94,102,106,108,105,96,81,59,35,17,1])
    cosine = np.cos(a)
    x = w*np.sin(a)
    z = np.where(cosine>0,f*cosine*(1+.18*np.sin(a)**2),b*cosine)
    level = y+sat((-y-25)/82)*(1-cosine)*sat((y+115)/24)*10
    return x,level,z


def smile_arc(x, width, lift, bias):
    # Relaxed lips have a flat central span. A smile draws up the
    # corners and spreads into the cheek without extending the smile across the face.
    t = sat(abs(x)/width)
    eased = t*t*(3-2*t)
    return (lift+bias*np.sign(x))*eased*(.38+.62*t)


def landmarks(c,x,y):
    s = abs(x)
    eye = s-c.spacing
    line = y-c.tilt*eye/14-.45*np.sign(x)*np.sin(c.age)
    lift,bias,gap,_,arch,_,_ = EXPRESSION[c]
    # Couple raised mouth corners to malar and lower lid motion.
    line -= .13*lift*bell(eye,15)
    mouth = y+63-smile_arc(x,c.mouth,lift,bias)+.55*bell(x,4)
    bow = 4+1.8*bell(s-5,3)-1.1*bell(s,2)
    brow = y-(15+c.tilt)-(.85+c.cheek*.56)*bell(eye-6,12)+.005*eye**2
    brow -= arch*np.sign(x)*bell(eye,19)+.22*lift
    return s,eye,line,mouth,bow,brow


def lids(c,e):
    lift,_,_,extra,_,_,_ = EXPRESSION[c]
    width = 14.8-.04*(c.age-32)
    lid = sat(1-(e/width)**2)**.68
    upper = (5.85-.032*(c.age-30)+extra-.09*lift)*lid
    lower = (-3.95-.13*c.tilt-extra*.3+.22*lift)*lid
    return lid,upper,lower


def face(c,a,y):
    x,level,z = cranium(c,a,y)
    s,e,l,m,b,r = landmarks(c,x,y)
    g = bell
    lift,bias,gap,*_ = EXPRESSION[c]
    tension = lift+bias*np.sign(x)
    dz = (4+c.cheek+.44*tension)*g(s-38,20)*g(y+22-.72*tension,17)
    dz -= .36*tension*g(s-c.mouth,4)*g(m,5)
    dz -= .5*gap*g(x,15)*g(m,2)
    dz += 4*g(r,8)*g(e,22)-6*g(l,10)*g(e,19)
    # Round the eyeball beneath the lids. Keep the tear trough and the
    # softer pad below it aligned with each individual's expression.
    lid,upper,lower = lids(c,e)
    dz += 4.7*g(e,12.5)*g(l,6.8)
    dz += lid*(1.1*g(l-upper,2.1)+.79*g(l-lower,2.4))
    # Fold over the upper tarsal plate, tapering out at both canthi.
    crease = upper + 2.7 + .65*lid
    dz -= .68*lid*g(l-crease,1.45)
    dz += .48*g(e+11.8,2.7)*g(l+.5,1.9)
    dz -= (.6+.023*c.age)*g(l-lower+4,3.1)*g(e+4,12)
    dz += 2.6*g(x,17+c.chin)*g(y+94,10)
    dz -= 1.7*g(s-43,15)*g(y+51,16)
    dz += (c.nose*.61)*g(x,c.bridge*.74)*g(y+18,24)
    dz += (c.nose*.61)*g(x,c.bridge*.95)*g(y+31,10.5)
    dz += 8*g(s-c.bridge,5.7)*g(y+36,5.8)
    dz -= 3*g(s-8,3)*g(y+39,2)
    dz += 4*g(x,24)*g(m,16)-1.3*g(x,2)*g(y+49,6)
    # Separate both lip volumes as the jaw opens. Compress the outer
    # cheeks towards the lifted corners on the stronger side of a smile.
    half = .5*gap*sat(1-(s/c.mouth)**2)
    dz += (2.5*g(m-b*.6-half,3.4)+3.1*g(m+3.8+half,3.4)
           -1.7*g(m,1.3+half))*g(x,c.mouth*.87)
    dz += .28*tension*g(s-c.mouth-8,10)*g(m-9,11)
    dz -= .16*tension*g(s-c.mouth-3,3)*g(m-2,5)
    dz -= 2.1*g(m+12,4)*g(x,16)
    return x,level,z+sat(np.cos(a)*3)*dz


def image(values):
    return Image.fromarray(np.clip(values,0,255).astype('u1')).convert('RGBA')


# Reserve the left margin for ears and neck. Only compress the rear of
# the skull; keep the original texel density across eyes, nose and lips.
def face_uv(u):
    return np.interp(u, [0, .2, 1], [.12, .2, 1])


def atlas_angles(u):
    return angles(np.interp(u, [.12, .2, 1], [0, .2, 1]))


def neck_planes(a, t):
    # Paired sternocleidomastoids run from the sternum to behind the ears.
    side = np.abs(a)
    band = bell(side-(.23+1.52*t), .19+.13*t)*bell(t-.45, .48)
    hollow = bell(side, .32)*bell(t-.16, .12)
    return band, hollow


def neck_surface(u, t, male):
    a = np.pi*(2*u-1)
    band, hollow = neck_planes(a, t)
    radius = (47 if male else 40)+23*bell(t,.27)+7*bell(t-1,.28)
    radius += (4.3 if male else 3.2)*band-5*hollow
    throat = (4.2 if male else 1.8)*bell(a,.31)*bell(t-.47,.11)
    return (radius*np.sin(a), -218+164*t,
            radius*1.07*np.cos(a)-31+21*t+throat)


def neck_uv(u, t):
    return .015 + .082*u, .96 - .32*t


def angles(u):
    return np.interp(u,[0,.16,.84,1],[-np.pi,-1.14,1.14,np.pi])


def dermis(c,x,y,grain,rng):
    # Multi-scale colour variation and irregular freckles. Only the face
    # receives sun spots; the back of the head uses the same base tone.
    def noise(size):
        field = Image.fromarray(rng.standard_normal((size,size)).astype('f4'))
        return np.asarray(field.resize((512,512),Image.Resampling.BICUBIC))
    mottling = 3*noise(38)+1.8*noise(87)+noise(220)
    color = rgb(c.skin)+mottling[...,None]*[.88,1.14,1.22]+grain[...,None]*3
    flecks = (noise(184)>1.9)*bell(y+19,20)*bell(abs(x)-31,26)
    color -= flecks[...,None]*[18,21,17]
    older = sat((c.age-31)/28.)
    forehead = sum(bell(y-h-.001*x*x-1.1*np.sin(.1*x),.9) for h in [31,38,46])
    lines = forehead*bell(x,39)
    for angle in [.1,.36,.57]:
        lines += bell(y+3+angle*(abs(x)-46),.72)*bell(abs(x)-53,7)
    fold = bell(abs(x)-18-.29*(-y-42),1.55)*bell(y+56,14)
    color *= 1-((.05+.14*older)*fold+older*.145*lines)[...,None]
    if c.style in ('fade','recede','parted','sweep','officer','buzz','cap'):
        stubble = sat((-y-50+.18*abs(x))/29)*sat((abs(x)-18)/12+(-y-76)/18)
        color = mix(color,rgb(c.hair),stubble*(.16+.067*grain))
    return color


def relief(c):
    # Tangent-space detail corresponding to the same UV chart as the skin.
    u,v = np.meshgrid((np.arange(512)+.5)/512,(np.arange(512)+.5)/512)
    y = 104-v*219
    a = atlas_angles(u)
    x,_,_ = cranium(c,a,y)
    s,e,l,m,b,r = landmarks(c,x,y)
    lid,upper,lower = lids(c,e)
    h = 1.6*bell(e,10.5)*bell(l,5.8)
    h += .79*bell(l-upper,1.5)*lid + .56*bell(l-lower,1.6)*lid
    h -= .44*bell(l-upper-2.8,1)*lid
    h += .62*bell(m-b*.52,1.8)*bell(x,c.mouth*.78)
    h += .48*bell(m+3,1.7)*bell(x,c.mouth*.74)
    h -= .76*bell(s-8,2.4)*bell(y+39,1.65)
    # Broad pores around the nose and fine lip furrows. Keep the eye wet.
    pores = np.random.default_rng(int(c.age*113+c.nose)).normal(0,.046,x.shape)
    opening = sat(upper-l)*sat(l-lower)
    h += pores*(1-opening)*(.42+.58*bell(x,23))
    h += .053*np.sin(2.3*x+.25*m)*bell(m,4)*bell(x,c.mouth)
    h *= sat(3*np.cos(a))
    dv,du = np.gradient(h)
    vectors = unit(np.stack([-du*.69,-dv*.54,np.ones_like(du)],axis=-1))
    return image((vectors+1)*127.5)


def lip_mask(m, bow, lip, half):
    # Limit the soft edge to the mouth. The vertical feather alone leaves
    # a half-strength stripe at m=0 even where lip width has reached zero.
    feather = sat((np.where(m > 0, bow, 5.6)*lip + half - abs(m) + 1.1)/2.1)
    return feather * sat(lip*7)


def face_occlusion(a, e, l, upper, opening, density):
    # Indirect light reaches the lower lid more easily than the recess
    # under the brow. Keep the atlas margins and exposed cheeks clear.
    socket = bell(e, 17)*bell(l-2, 9)
    lid = opening*(.23+.26*bell(l-upper, 4))
    shadow = (.19*socket+lid)*sat(3*np.cos(a))
    return 1 - np.maximum(shadow, .22*density)


def complexion(c,seed):
    u,v = np.meshgrid((np.arange(512)+.5)/512,(np.arange(512)+.5)/512)
    y = 104-v*219
    a = atlas_angles(u)
    x,_,_ = cranium(c,a,y)
    s,e,l,m,b,r = landmarks(c,x,y)
    rng = np.random.default_rng(seed)
    grain = rng.standard_normal(x.shape)
    g = bell
    base = rgb(c.skin)
    skin = dermis(c,x,y,grain,rng)
    skin += (g(s-42,20)*g(y+26,18)+g(x,14)*g(y+32,11))[...,None]*[11,-7,-5]
    skin *= (1-.21*g(e,21)*g(l,12)-.12*g(m+12,4)*g(s,19)
             -.12*g(s-14,4)*g(y+38,6)-.12*g(y+42,3)*g(x,14))[...,None]
    skin = mix(skin,base*[.43,.31,.26],g(r,2.2)*g(e,19))
    brows = sat((2.35-.045*e-abs(r+.38*grain))*1.7)*sat((21-abs(e))/5)
    hairs = .5+.5*np.cos(3.8*e+.24*r*e+grain*.65)
    skin = mix(skin,rgb(c.hair)*.58,brows*(.53+.39*hairs))
    # The mouth corners follow the individual smile curvature.
    lip = sat(1-(s/c.mouth)**2)
    lift,bias,gap,_,_,dx,dy = EXPRESSION[c]
    # Soft vermilion boundary, raised commissures, and a thin moist seam.
    half = .5*gap*lip
    vermilion = lip_mask(m,b,lip,half)
    # A softer lower lip and shaded upper lip keep the smile from
    # reading as a single painted line at portrait distance.
    skin = mix(skin,base*[.97,.68,.74],vermilion)
    skin *= (1-.105*vermilion*sat(m/3))[...,None]
    skin *= (1-.11*g(m-2-half,2)*lip)[...,None]
    skin += (g(m+2.8+half,1.3)*lip)[...,None]*[12,9,9]
    seam = sat((half+.70-abs(m))*1.25)*sat(lip*5)
    # Fade the seam into the softer corners. Avoid a dark painted
    # stripe across closed lips at the scale of an in-game portrait.
    seam *= .68+.32*sat(half)+.09*lip*(1-sat(half))
    skin = mix(skin,base*[.30,.17,.19],seam)
    if gap>1.5:
        teeth = sat((half-.4-abs(m-.25))*1.75)*sat((lip-.3)*2)
        skin = mix(skin,np.array([183,164,146]),teeth)
    corner = g(s-c.mouth,2.5)*g(m,2.1)
    fold = g(s-19-.31*(-y-42),2.3)*g(y+52,12)
    pull = sat((lift+bias*np.sign(x))/8)
    skin *= (1-(.13+.14*pull)*corner-.11*pull*fold)[...,None]
    skin += (pull*g(s-c.mouth-8,10)*g(m-9,11))[...,None]*[8,2,1]
    skin = mix(skin,base*.19,g(s-8,3.6)*g(y+38.7,1.85))
    # Socket shadows, wet lash line and almond-shaped palpebral opening.
    lid,upper,lower = lids(c,e)
    skin *= (1-.19*g(l-upper-3,1.1)*lid-.1*g(l-lower+3,1.4)*lid)[...,None]
    opening = sat((upper-l+.4)*1.6)*sat((l-lower+.45)*1.6)*sat(lid*8)
    # Shift both pupils together, accounting for the mirrored eye coordinates.
    iris_x = e-np.sign(x)*dx+.55
    iris_y = l-.78-dy
    pupil = np.hypot(iris_x,iris_y)
    angle = np.arctan2(iris_y,iris_x)
    fibres = np.sin(47*angle+.5*pupil)+.6*np.cos(71*angle-.9*pupil)
    iris = (rgb(c.iris)+[6,4,1])*(1+.15*fibres+.06*grain)[...,None]
    iris += (g(pupil-3.2,.65)*(.8+.2*fibres))[...,None]*[24,14,4]
    iris *= (1-.58*g(pupil-5.4,.8))[...,None]
    white = (1-.38*(e/15)**2)[...,None]*[184,175,164]
    white += (g(e+12,2.4)*g(l,3.2))[...,None]*[16,-23,-19]
    # A pale lower arc from diffuse sky bounce, interrupted by the lid.
    bounce = g(pupil-4.4,.92)*sat((-iris_y-1)/3)*sat((l-lower)/2)
    iris += bounce[...,None]*[13,14,16]
    eye = mix(white,iris,sat(6.25-pupil))
    eye = mix(eye,np.array([13,10,9]),sat((3.55-pupil)*1.8))
    eye *= (1-.42*g(l-upper,3))[...,None]
    eye = mix(eye,np.array([245,243,239]),g(iris_x+np.sign(x)*1.95,1.39)*g(iris_y-2,1.23))
    eye *= (1-.14*g(abs(e)-11,3))[...,None]
    # The tear duct interrupts the bright sclera at the nasal corner.
    duct = g(e+12.4,2.6)*g(l+.4,1.65)
    eye = mix(eye,base*[.83,.55,.62],duct)
    skin = mix(skin,eye,opening)
    # Tear meniscus catches a broken highlight and softens the lower rim.
    water = g(l-lower-.31,.42)*lid*sat(1-(e/11)**2)
    skin += (g(l-lower+.81,.52)*lid)[...,None]*[16,10,11]
    skin += water[...,None]*[35,35,32]
    # The lash line thickens outwards and softens into the inner corner.
    outer = sat((e+12)/24)
    lashes = g(l-upper-.16,.64+.66*outer)*sat(lid*5)
    skin = mix(skin,base*.12,lashes*(.64+.36*outer))
    skin *= (1-.13*lid*g(l-upper-2.7-.65*lid,1.1))[...,None]
    skin = mix(skin,base*.52,g(l-lower,.65)*sat(lid*4))
    skin = mix(base+grain[...,None]*2.5,skin,sat(3*np.cos(a)))
    skin *= (.84+.16*sat((y+109)/20))[...,None]
    rough = 169+grain*5-26*g(x,15)*g(y+19,26)
    # Suppress the broad blue environment reflection washing out the iris.
    rough -= (32*opening+37*water+24*vermilion+11*g(r,4)*g(e,18))*sat(3*np.cos(a))
    # Allocate the edge of the atlas for ear cartilage.
    ear = (u-.061)/.04
    inner = bell(ear, .48)*bell(v-.47,.051)
    skin = mix(skin,base*[.64,.42,.41],inner*.86)
    # Bake soft contact at the jaw and collar without painting a fixed
    # directional shadow into the face. Extend into the mip gutters.
    neck = (u < .108) & (v > .60)
    height = sat((.96-v)/.32)
    azimuth = np.pi*(2*sat((u-.015)/.082)-1)
    front = .5+.5*np.cos(azimuth)
    band, hollow = neck_planes(azimuth, height)
    jaw = sat((height-.32)/.36)
    jaw = jaw*jaw*(3-2*jaw)
    shade = 1-.23*jaw*(.75+.25*front)-.16*bell(height,.18)
    shade += .035*band-.11*hollow-.09*front*bell(height-.62,.16)
    skin[neck] = base*(shade[neck]+.009*grain[neck])[:,None]
    rough[neck] = 178
    density = scalp(c,a,y,grain)
    skin = mix(skin,rgb(c.hair)*.76,density*.89)
    ao = face_occlusion(a,e,l,upper,opening,density)
    return image(skin), image(np.stack([255*ao,rough,np.full_like(x,255)],axis=2))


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
    # Resolve eyelid rims and lip contours at roughly 1.5 mm intervals.
    u,t = grid(176,144)
    mesh.add(face(c,angles(u),219*t-115),(face_uv(u),1-t))
    # Neck flares into the collar; transfer the lower rings to the spine.
    u,t = grid(48,20)
    mesh.add(neck_surface(u,t,male),neck_uv(u,t),t)
    for sign in [-1,1]:
        # Concha, outer helix and antihelix share a folded elliptical disk.
        u,t = grid(26,12)
        a = np.pi*2*u
        d = .005+.995*t
        h = 30*d*np.sin(a)
        z = 16*d*np.cos(a)*(1+h*.008)-.21*h
        profile = 5+5*bell(d-.84,.12)+3*bell(d-.54,.10)-5*bell(d-1,.05)
        if c.style in ('long','bob','fringe','waves'):
            profile *= .54
        mesh.add((sign*(c.skull-1+profile-z*.16),h-11,z-6),
                 (.061+.037*d*np.cos(a),.47-h*.0033),reverse=sign<0)
    return mesh.pack()


def roots(c,a):
    """Hairline height in the shared cylindrical scalp coordinates."""
    style = c.style
    front = sat((np.cos(a)-.32)*1.65)
    volume = {'crop':10,'crest':21,'sweep':13,'bob':15}.get(style,8)
    hairline = 57 if style!='fringe' else 11
    hairline += 14 if style=='recede' else 0
    edge = -66+66*sat((np.cos(a)+.85)*1.12)+hairline*front
    if style in ('bob','sweep','crop','parted','crest','long','waves'):
        edge -= (11+volume)*bell(a+.43*np.sign(c.part),.45)
        edge += 5*bell(a-c.part,.18)
    # The hairline follows the cut. Open a temple on the parting side
    # and let the opposite section fall in a continuous diagonal.
    if style in ('sweep','parted','bob','waves','long','crop'):
        across = a*np.sign(c.part)
        drop, rise = {'sweep':(12,9), 'parted':(4,12), 'bob':(9,4),
                      'waves':(7,8), 'long':(3,10), 'crop':(-7,2)}[style]
        edge += front*(rise*bell(across-.36,.36)-drop*bell(across+.51,.39))
    if style=='fringe':
        edge += front*(13*bell(a-c.part,.24)+6*bell(abs(a)-.68,.26))
    edge += 3*np.sin(5*a+c.part*6)+1.3*np.sin(11*a)
    if style=='bald':
        edge += 155*front
    # Widows peak, temple recesses and asymmetry follow the part.
    edge += (4+c.age*.054)*bell(abs(a)-.65,.23)*front
    edge -= (1.5+c.cheek*.58)*bell(a-.12*c.part,.24)
    edge += .52*np.sin(21*a+c.age)+.26*np.cos(37*a+5*c.part)
    return np.minimum(edge,103)


def scalp(c,a,y,grain):
    # Restrict to the front and sides: leave the ear and neck margin clear.
    depth = y-roots(c,a)
    flow = a + .003*depth*np.sin(3*a+c.part)+.006*c.part*depth
    wisps = .45*np.cos(137*flow+c.age)+.35*np.sin(213*flow)+.2*grain
    # Taper short strands into the forehead well before the mesh edge.
    clump = np.sin(31*flow+c.age)+.7*np.cos(49*flow+c.part)
    tips = 11.5+1.9*clump
    strand = sat(.42+.48*wisps+.21*np.cos(93*flow+clump)+.12*grain)**2
    density = sat((depth+12+2.7*wisps)/16)
    density = density*density*(3-2*density)
    density += (1-density)*.40*strand*sat((depth+tips)/8)
    density *= sat((1.65-abs(a))/.37)
    if c.style=='bald':
        density *= sat((96-y)/16)
    return density


def forelocks(mesh, c, shell):
    # Tapered three-vertex strips. Start on the forehead side of the
    # hairline, run over the shell and tuck the root beneath the crown.
    rng = np.random.default_rng(c.age*101 + int(c.skull))
    u,t = grid(2,7)
    width = shell.shape[1]-1
    # Keep the temple locks stable. Stagger fine overlapping strands
    # along the hairline, leaving a wider opening around the part.
    temples = (-1.24, -1.13, -.99, .96, 1.10, 1.19)
    fringe = [a for a in np.linspace(-.91,.91,39) if abs(a-c.part)>.055]
    for center in (*temples, *fringe):
        angle = center+rng.uniform(-.036,.036)
        length = rng.uniform(1,5) * (1.45 if c.style in ('waves','long','sweep') else 1.)
        sweep = (.17*np.tanh(4*(angle-c.part))-.16*c.part)*(1-t)**1.6
        spread = rng.uniform(.012,.031)*(.06+.94*np.sin(t*2.4))
        if abs(center)<.95:
            # Offset the tips with the direction of the comb. Vary width
            # independently of length to avoid a regular sawtooth silhouette.
            sweep *= .62
            spread *= rng.uniform(.36,.79)
            length *= .42 if c.style=='fringe' else rng.uniform(.8,1.6)
        theta = angle+sweep+(2*u-1)*spread
        col = (.5+theta/(2*np.pi))*width
        row = t*rng.uniform(.25,.45)*(shell.shape[0]-1)
        i,j = row.astype(int),col.astype(int)
        f,h = (row-i)[...,None],(col-j)[...,None]
        a = shell[i,j]*(1-h)+shell[i,j+1]*h
        b = shell[i+1,j]*(1-h)+shell[i+1,j+1]*h
        x,y,z = (a*(1-f)+b*f).transpose(2,0,1)
        drop = length*(1-t)**3
        relief = 1.2+1.4*np.sin(np.pi*t)+.75*(1-(2*u-1)**2)-6*t**5
        relief += .24*drop
        mesh.add((x+relief*np.sin(theta),y-drop,z+relief*np.cos(theta)),
                 (.5+theta/(2*np.pi),.89-.49*t))


def haircut(c,male,joints):
    mesh = Surface(male,joints)
    style = c.style
    u,t = grid(192,32)
    a = (u-.5)*2*np.pi
    front = sat((np.cos(a)-.32)*1.65)
    volume = {'buzz':2,'recede':5,'crop':10,'curl':19,'crest':21,'sweep':13,
              'bob':15,'fringe':12,'patrol':2,'hood':2,'cap':2,'officer':2}.get(style,8)
    edge = roots(c,a)
    # Extend the shell into the fine hair zone. Alpha coverage below
    # blends this overlap into the short hairs painted on the scalp.
    edge -= (2+1.5*front)*sat((102-edge)/14)
    if style in ('bob','fringe','long','sweep','parted','crop','waves','bun','pony','crest'):
        # Vary the fall in coherent locks, with finer irregular tips.
        strand = a + .24*np.sign(c.part)*np.sin(np.pi*t)
        edge -= front*(2.2*np.cos(16*strand+c.age)+1.4*np.sin(29*strand)+
                       4*bell(strand+c.part,.22))*bell(t,.22)
    y = edge+(104-edge)*t
    x,level,z = cranium(c,a,y)
    # Turn the crown around the parting instead of converging on a spike.
    comb = a + .26*c.part*np.sin(np.pi*t) + .045*np.sin(5*a+3*t)
    wave = np.sin(17*comb+t*6)+.6*np.sin(29*comb+t*8)
    wave *= 1-t**3
    thick = (volume+wave*volume*.08)*(1-.62*bell(a-c.part,.09))
    thick *= .085+.915*sat(t*6)
    thick *= 1 + .145*front*np.sin(19*a+7*t+c.age)*bell(t-.26,.25)
    if style in ('bob','sweep','parted','crop','long'):
        thick += front*bell(a+.41*np.sign(c.part),.47)*bell(t-.28,.3)*12
    if style=='curl':
        thick += 4*np.sin(23*a)*np.cos(t*42)
    side = sat((104-y)/29)**.5
    top = sat((y-4)/82)
    lift = thick*top*(1-t**6)+volume*t**6
    if style=='crest':
        lift += 16*front*bell(a,.46)*(1-t)
    if style=='bald':
        lift *= 1-front*2
        side *= 1-front*2
    # Sweep the forelock sideways, keep the roots anchored.
    sway = -c.part*22*front*np.sin(np.pi*t)
    # Keep the atlas cut on the duplicated seam, not two locks apart.
    shell = np.stack((x+np.sin(a)*side*thick+sway,level+lift,z+np.cos(a)*side*thick),axis=-1)
    mesh.add(tuple(shell.transpose(2,0,1)), ((.5+511*u)/512,.98-.96*t))
    if style in ('bob','fringe','long','sweep','parted','crop','waves','bun','pony','crest'):
        forelocks(mesh,c,shell)
    if style in ('bob','long','waves','fringe'):
        u,t = grid(48,16)
        a = .89+u*(2*np.pi-1.78)+.08*np.sin(4*t+c.part)
        length = dict(bob=119,long=234,waves=196,fringe=110)[style]
        end = -length+7*np.sin(a*7)+5*np.sin(a*19)
        y = end+(62-end)*t
        wave = (6 if style=='waves' else 2)*np.cos(11*a+t*16)
        rad = c.skull+volume+wave+8*(1-t)-19*t**5
        # Keep the hair outside the helix, including the valleys of waves.
        rad += 10*bell(y+7,32)*bell(np.cos(a),.35)
        rad += 3*bell(y+58,53)*np.sin(a*23+t*4)
        mesh.add((rad*np.sin(a)+10*c.part*(1-t),y,(rad+18)*np.cos(a)-7-12*(1-t)),
                 (.012+.976*u,.98-.95*t))
    if style=='bun':
        u,t = grid(28,16)
        a,h = 2*np.pi*u,(t-.5)*3.13
        twist = a+2*h
        rad = (44+3*np.cos(twist*7))*np.cos(h)
        mesh.add((rad*np.sin(a),39*np.sin(h)+80,rad*np.cos(a)-78),
                 (.04+.92*u,.96-.92*t))
    if style=='pony':
        # Separate tapered locks gathered at the nape.
        for k in range(9):
            u,t = grid(8,12)
            phase = k*2.4
            a = u*2*np.pi
            width = (8+6*np.sin(t*2.8))*sat(t*5+.025)
            spread = 18*(1-t**4)
            dx = np.sin(phase)*spread+7*np.sin(4*t+phase)
            dz = np.cos(phase)*spread-137+49*t**6+13*t
            mesh.add((dx+width*np.sin(a),65-(1-t)*(192+13*np.cos(phase)),
                      dz+width*np.cos(a)),(.03+.11*u+.085*k,.98-.95*t))
    return mesh.pack()


def strands(c,seed):
    rng = np.random.default_rng(seed)
    u,t = grid(511,255)
    # Both sides of the UV cut must sample the same lock of hair.
    angle = (u % 1)*2*np.pi
    wave = angle+.046*np.sin(4*t+2*angle)+.62*c.part*t
    wave += .016*np.sin(5*angle-3*t+seed)*t
    phase = np.mod(wave*512/(2*np.pi),512).astype(int)
    value = 1+.10*np.sin(wave*23)+.065*np.cos(wave*51)+rng.normal(0,.145,512)[phase]
    # Break up the broad radial highlight with smaller interleaved locks.
    value *= .76+.24*bell(t-.35-.08*np.sin(13*wave+seed),.22)
    value *= 1+.11*np.sin(72*wave+2*t)+.07*np.cos(116*wave-4*t)
    # Shadow the roots along the part, with irregular ribbons of light
    # following the comb direction rather than a uniform cap highlight.
    part = np.cos(angle-np.pi-c.part-.16*np.sin(t*np.pi))
    value *= 1-.34*bell(1-part,.017)*sat(t*3)
    value *= 1-.19*bell(t-.87,.125)
    value *= .91+.11*np.sin(6*wave+5*t)+.13*bell(t-.45-.12*np.cos(wave*5),.13)
    dy,dx = np.gradient(value)
    dx[:,0] = dx[:,-1] = (value[:,1]-value[:,-2])*.5
    normal = unit(np.stack((-dx*1.25,-dy*.75,np.ones_like(dx)),axis=-1))
    # Fine tapered ends across the perimeter; retain a fully covered core.
    filament = rng.uniform(-1,1,512)[phase]
    clump = .45*np.sin(wave*33)+.33*np.sin(wave*51)+.22*np.cos(wave*17)
    alpha = sat((.909-t+.012*clump+.025*filament)/.102+.5)
    color = image(rgb(c.hair)*value[...,None])
    color.putalpha(Image.fromarray(np.round(alpha*255).astype('u1')))
    return color, image((normal+1)*127.5)


def generate(name,joints):
    c = CAST[name]
    male = name.startswith('m')
    seed = int(name[1:])+1000*male
    color,orm = complexion(c,seed)
    yield *anatomy(c,male,joints),color,orm,relief(c)
    dye,fibers = strands(c,seed)
    yield *haircut(c,male,joints),dye,None,fibers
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
        h = 29+93*t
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
    return *mesh.pack(),image(value[...,None]*[.92,.98,1.13]),None,None
