"""수정 골렘 반짝. blender --background --python golem.py

받은 모형(golem_base.npz)을 수정 덩어리로 가르고, 빈 배와 칼날 팔과 금빛 뿔을 더한다. 좌표는 게임의 것(위가 y, 앞이 -z)이다."""
import math,os,bpy,bmesh,numpy as np
import openvdb as vdb
from mathutils import Vector
HERE=os.path.dirname(os.path.abspath(__file__))+"/"
K,FLOOR,STEP=3.75,-1.7,0.028
LO=np.array([-2.6,-1.76,-1.5]); HI=np.array([2.6,2.7,1.6])
SIZE=np.ceil((HI-LO)/STEP).astype(int)
SHOULDER,ELBOW,HIP,KNEE,ANKLE=(1.0,1.08,0.05),(1.42,0.55,0.05),(0.42,-0.14,0.02),(0.51,-0.80,0.0),(0.56,-1.36,0.06)
CORE=np.array([0.0,0.36,-0.30])
BONES={"Hips":(None,(0,-0.1,0)),"Chest":("Hips",(0,0.55,0.12)),"Head":("Chest",(0,1.25,-0.25)),"Core":("Hips",tuple(CORE))}
BONES|={"Eye":("Head",(.13,1.36,-.77)),"Shard1":("Chest",(-.62,1.95,-.05)),"Shard2":("Chest",(-.86,1.80,-.2)),"Shard3":("Chest",(.80,1.98,.2))}
for s,e in((1,"R"),(-1,"L")):
    f=lambda p:(p[0]*s,p[1],p[2])
    BONES|={"Arm"+e:("Chest",f(SHOULDER)),"Fore"+e:("Arm"+e,f(ELBOW)),"Thigh"+e:("Hips",f(HIP)),"Shin"+e:("Thigh"+e,f(KNEE)),"Foot"+e:("Hips",f(ANKLE))}
SEEDS={"Head":[(0,1.42,-.62)],"Chest":[(.35,1.0,-.25),(-.35,1.0,-.25),(0,1.15,.25),(.45,.95,.3),(-.45,.95,.3)],"Belly":[(0,.42,-.15),(.3,.42,-.1),(-.3,.42,-.1)],"Hips":[(0,-.16,0),(.22,-.08,-.1),(-.22,-.08,-.1)]}
for s,e in((1,"R"),(-1,"L")):
    SEEDS|={"Arm"+e:[(s*1.18,1.05,.05),(s*1.22,.8,.05)],"Fore"+e:[(s*1.55,.3,0),(s*1.6,-.2,-.1),(s*1.6,-.6,-.1)],"Thigh"+e:[(s*.5,-.3,0),(s*.5,-.56,0)],"Shin"+e:[(s*.52,-.98,.05),(s*.55,-1.16,.08)],"Foot"+e:[(s*.57,-1.52,-.08)]}
GAP=0.035

def rgb(c):
    v=np.array([c>>16&255,c>>8&255,c&255])/255; return np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4)
def grid():
    a=[LO[i]+STEP*np.arange(SIZE[i]) for i in range(3)]; return np.stack(np.meshgrid(*a,indexing="ij"),-1).astype("f4")
def solid(v,q):
    """닫힌 겉면까지의 거리. 안이 음수다."""
    t=(v-LO)/STEP
    g=vdb.FloatGrid.createLevelSetFromPolygons(t.astype("f4"),triangles=q.astype("u4"),quads=np.zeros((0,4),"u4"),halfWidth=10)
    out=np.empty(SIZE,"f4"); g.copyToArray(out); return out*STEP
def hull(points):
    """점들의 볼록 껍질의 (법선, 거리)."""
    b=bmesh.new(); [b.verts.new(p) for p in points]; bmesh.ops.convex_hull(b,input=b.verts[:]); b.normal_update()
    c=np.mean(points,0); out=set()
    for f in b.faces:
        n=np.array(f.normal); d=n@np.array(f.verts[0].co)
        if n@c>d: n,d=-n,-d
        out.add((*np.round(n,4),round(float(d),4)))
    b.free(); return np.array(list(out))
def inside(P,planes):
    d=np.full(P.shape[:-1],-9.0,"f4")
    for *n,w in planes: np.maximum(d,P@np.array(n,"f4")-np.float32(w),out=d)
    return d
def surface(d):
    g=vdb.FloatGrid(3*STEP); g.gridClass=vdb.GridClass.LEVEL_SET; g.copyFromArray(np.clip(d,-3*STEP,3*STEP).astype("f4"),tolerance=0)
    p,_,q=g.convertToPolygons(isovalue=0); return p*STEP+LO,q[:,::-1]
def blade(s):
    """팔뚝을 이루는 큰 칼날의 겉. 어깨 위로 솟고 바닥까지 안쪽으로 휘어 내려온다."""
    r=np.random.default_rng(5 if s>0 else 9)
    hulls=[]
    # (높이, 가운데 x, 반폭 x, 가운데 z, 반폭 z)
    top=1.98 if s>0 else 2.2
    rows=[(top,1.52,.04,.16,.04),(1.55,1.58,.20,.12,.17),(.95,1.64,.36,.06,.33),(.2,1.70,.46,.0,.40),(-.5,1.70,.38,-.08,.36),(-1.05,1.52,.23,-.16,.24),(-1.64,1.20,.02,-.26,.02)]
    for a,b in((0,4),(2,6),(3,7)):
        pts=[]
        for y,x,w,z,t in rows[a:b]:
            n=6; o=r.uniform(0,1)
            for i in range(n):
                u=(i+o)/n*math.tau; pts.append((s*(x+w*math.cos(u)*r.uniform(.85,1.08)),y+r.uniform(-.06,.06),z+t*math.sin(u)*r.uniform(.85,1.08)))
        hulls.append(hull(pts))
    return hulls
def rough(rows,seed,n=7):
    """높이마다 (y, x, 반폭 x, z, 반폭 z)인 테를 둘러싸는 각진 덩어리."""
    r=np.random.default_rng(seed); pts=[]
    for y,x,w,z,t in rows:
        o=r.uniform(0,1)
        for i in range(n): u=(i+o)/n*math.tau; pts.append((x+w*math.cos(u)*r.uniform(.88,1.08),y+r.uniform(-.05,.05),z+t*math.sin(u)*r.uniform(.88,1.08)))
    return hull(pts)
def parts():
    P=grid(); base=np.load(HERE+"golem_base.npz"); v=base["V"]; v=np.c_[-v[:,0],v[:,2],v[:,1]]*K; v[:,1]+=FLOOR
    body=solid(v,base["T"])
    names=list(SEEDS); near=np.full((len(names),*P.shape[:-1]),99.,"f4")
    for i,n in enumerate(names):
        for p in SEEDS[n]: near[i]=np.minimum(near[i],((P-np.array(p,"f4"))**2).sum(-1))
    out={}
    order=np.sort(near,0)
    for i,n in enumerate(names):
        other=np.where(near[i]==order[0],order[1],order[0])
        # 갈라진 틈. 두 씨앗에서 같은 거리인 면에서 조금씩 물러난다.
        d=(np.sqrt(near[i])-np.sqrt(other))*.5+GAP/2
        out[n]=np.maximum(body,d)
    del near,order
    # 빈 배. 가슴 밑과 골반 위를 핵 둘레로 파낸다.
    q=(P-CORE.astype("f4"))/np.array([.62,.40,.62],"f4"); hole=(1-np.sqrt((q**2).sum(-1)))*.42
    X,Y,Z=P[...,0],P[...,1],P[...,2]
    # 핵을 받치는 그릇. 앞이 낮고 옆으로 갈수록 들쭉날쭉 높다.
    bowl=inside(P,rough([(-.50,0,.20,.04,.18),(-.28,0,.46,.02,.36),(.08,0,.66,.02,.52),(.62,0,.74,.04,.56)],21,9))
    rim=Y-(.02+.62*np.abs(X)+.16*np.clip(Z,0,1)+.07*np.sin(X*17)*np.sign(np.sin(X*11+1)))
    out["Hips"]=np.maximum(np.minimum(out["Hips"],bowl),rim*.8)
    out["Chest"]=np.maximum(np.minimum(out["Chest"],inside(P,rough([(.62,0,.60,.02,.42),(.86,0,.88,.0,.60),(1.2,0,.92,.05,.58),(1.62,0,.52,.10,.40)],22,9))),(.60+.10*np.abs(X)+.06*np.sin(X*13+.6)-Y)*.9)
    for n in("Chest","Hips"): out[n]=np.maximum(out[n],hole)
    out.pop("Belly"); out["Spine"]=np.maximum(inside(P,rough([(-.15,0,.34,.34,.16),(.35,0,.30,.40,.13),(.95,0,.42,.32,.16)],23,6)),hole)
    # 외눈의 머리. 큰 두건 속에 어두운 눈구멍 하나가 있다.
    r=np.random.default_rng(3); pts=[]
    for y,w,z,t in((.92,.24,-.50,.20),(1.12,.42,-.52,.34),(1.45,.50,-.42,.42),(1.72,.36,-.36,.34),(1.88,.14,-.30,.14)):
        o=r.uniform(0,1)
        for k in range(7): u=(k+o)/7*math.tau; pts.append((w*math.cos(u)*r.uniform(.88,1.08),y+r.uniform(-.05,.05),z+t*math.sin(u)*r.uniform(.88,1.08)))
    head=inside(P,hull(pts)); eye=np.sqrt((((P-np.array([.13,1.36,-.92],"f4"))/np.array([1.15,.95,1.5],"f4"))**2).sum(-1))-.21
    # 구멍의 속은 짙은 껍질을 따로 둘러 테두리가 또렷하다.
    out["Head"]=np.maximum(head,.045-eye); out["Socket"]=np.maximum(np.maximum(head+.012,eye-.075),-eye)
    out["Chest"]=np.maximum(out["Chest"],.05-head)
    for s,e in((1,"R"),(-1,"L")):
        # 받은 팔뚝과 주먹은 버리고 어깨에서 바로 칼날로 잇는다.
        d=np.full(P.shape[:-1],9.,"f4")
        for h in blade(s): d=np.minimum(d,inside(P,h))
        out["Fore"+e]=d; out["Arm"+e]=np.maximum(np.minimum(out["Arm"+e],inside(P,rough([(.62,s*1.20,.20,.05,.24),(.95,s*1.12,.32,.04,.36),(1.28,s*1.05,.30,.05,.34),(1.46,s*1.0,.16,.05,.2)],30+s))),.03-d)
        out["Arm"+e]=np.maximum(out["Arm"+e],.03-out["Chest"])
        thigh=inside(P,rough([(.30,s*.80,.10,.06,.12),(.02,s*.64,.27,.04,.28),(-.4,s*.62,.31,.0,.32),(-.76,s*.62,.22,-.02,.24)],40+s)); shin=inside(P,rough([(-.76,s*.63,.25,.0,.26),(-1.0,s*.66,.27,.02,.28),(-1.35,s*.60,.19,.04,.21),(-1.66,s*.54,.15,.02,.18)],50+s))
        out["Thigh"+e]=np.maximum(np.maximum(np.minimum(out["Thigh"+e],thigh),.03-out["Hips"]),-.77-Y)
        out["Shin"+e]=np.maximum(np.maximum(np.minimum(out["Shin"+e],shin),.03-out["Thigh"+e]),np.maximum(FLOOR-Y,Y+.70)); out["Foot"+e]=np.maximum(out["Foot"+e],.02-out["Shin"+e])
        # 받은 모형에 뭉툭하게 남은 가시를 자른다.
        out["Arm"+e]=np.maximum(out["Arm"+e],inside(P,np.array([(s*.5,.866,0,1.62)])))
    return out
FACES={"Head":260,"Chest":420,"Hips":300,"Spine":60,"Socket":130,"Arm":150,"Fore":300,"Thigh":170,"Shin":130,"Foot":90}
def facet(name,d):
    """큰 평면만 남긴 덩어리."""
    p,q=surface(d); m=bpy.data.meshes.new(name); m.from_pydata(p.tolist(),[],q.tolist()); o=bpy.data.objects.new(name,m); bpy.context.collection.objects.link(o)
    # 떨어져 나온 부스러기를 버린다.
    b=bmesh.new(); b.from_mesh(m); b.verts.ensure_lookup_table(); seen=set(); groups=[]
    for v in b.verts:
        if v in seen: continue
        stack,g=[v],[]; seen.add(v)
        while stack:
            a=stack.pop(); g.append(a)
            for e in a.link_edges:
                w=e.other_vert(a)
                if w not in seen: seen.add(w); stack.append(w)
        groups.append(g)
    big=max(map(len,groups)); bmesh.ops.delete(b,geom=[v for g in groups if len(g)<big*.12 for v in g],context="VERTS"); b.to_mesh(m); b.free()
    k=o.modifiers.new("d","DECIMATE"); k.ratio=min(1,FACES[name.rstrip("RL") if name not in FACES else name]/(2*len(m.polygons)))
    k=o.modifiers.new("p","DECIMATE"); k.decimate_type="DISSOLVE"; k.angle_limit=math.radians(3)
    m=bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get())); bpy.data.objects.remove(o); return m

def tint(a,b,t): return a+(b-a)*np.clip(t,0,1)
DEEP,BLUE,AZURE,CYAN,LINE,NAVY=[rgb(c) for c in(0x2C50C4,0x3C80DC,0x52A8F0,0x7CF0F6,0xB8F6FF,0x0E2A72)]
GOLD=[rgb(c) for c in(0xA86A08,0xE8A81C,0xFFD64A,0xFFF2A8)]
class Heap:
    """면을 모아 한 모형으로 낸다. 면마다 뼈 하나에 단단히 붙는다."""
    def __init__(self,name): self.name,self.at,self.faces,self.color,self.bone,self.normal=name,[],[],[],[],{}
    def add(self,b,bone,paint):
        """b의 모서리를 깎아 빛나는 줄로 만들고 paint(가운데, 법선, 꼭짓점들, 줄인지)로 칠한다."""
        b.normal_update(); sharp=[e for e in b.edges if len(e.link_faces)==2 and e.calc_face_angle(0)>math.radians(10)]
        old=set(b.faces); lay=b.faces.layers.int.new("line")
        got=bmesh.ops.bevel(b,geom=sharp,offset=self.width,offset_type="OFFSET",segments=1,affect="EDGES",clamp_overlap=True)
        for f in got["faces"]: f[lay]=1
        b.normal_update(); b.verts.index_update(); base=len(self.at); self.at+=[tuple(v.co) for v in b.verts]
        for f in b.faces:
            if f.calc_area()<1e-7: continue
            pts=np.array([v.co for v in f.verts]); self.faces.append([base+v.index for v in f.verts]); self.color.append(paint(pts.mean(0),np.array(f.normal),pts,bool(f[lay]))); self.bone.append(bone)
        b.free()
    def cells(self,m,bone,paint,size,flat,seed):
        """겉면을 수정의 단면처럼 여러 칸으로 가르고, 칸마다 한 평면처럼 칠한다. 칸 사이에는 밝은 줄이 지난다."""
        r=np.random.default_rng(seed); scale=np.array([1,flat,1.]); V=np.array([v.co for v in m.vertices])*scale; tris=[]
        for f in m.polygons:
            i=list(f.vertices); tris+=[(i[0],i[k],i[k+1]) for k in range(1,len(i)-1)]
        T=V[np.array(tris)]; area=np.linalg.norm(np.cross(T[:,1]-T[:,0],T[:,2]-T[:,0]),axis=1)/2; k=max(6,int(area.sum()/size**2))
        w=r.dirichlet([1,1,1],k*30); many=(T[r.choice(len(T),k*30,p=area/area.sum())]*w[:,:,None]).sum(1); S=[many[0]]; d=np.linalg.norm(many-S[0],axis=1)
        # 크기가 고르지 않아야 깨진 수정 같다.
        push=r.uniform(.2,1.3,len(many))**1.5
        for q in range(k-1): j=np.argmax(d*push) if q%5<3 else r.choice(np.flatnonzero(d>size*.35)); S.append(many[j]); d=np.minimum(d,np.linalg.norm(many-S[-1],axis=1))
        S=np.array(S); gap=np.linalg.norm(S[:,None]-S[None],axis=2)
        def split(poly,n,c):
            h=poly@n-c; a,b=[],[]
            for i in range(len(poly)):
                j=(i+1)%len(poly); (a if h[i]<=0 else b).append(poly[i])
                if (h[i]<=0)!=(h[j]<=0): q=poly[i]+(poly[j]-poly[i])*(h[i]/(h[i]-h[j])); a.append(q); b.append(q)
            return (np.array(a) if len(a)>2 else None),(np.array(b) if len(b)>2 else None)
        found=[]
        for t in T:
            c=t.mean(0); reach=np.linalg.norm(t-c,axis=1).max(); near=np.linalg.norm(S-c,axis=1); order=np.argsort(near); order=order[near[order]<=near.min()+2*reach+1e-6]
            for i in order:
                poly=t; planes=[]
                for j in np.argsort(gap[i])[1:22]:
                    n=(S[j]-S[i])/gap[i,j]; w=n@(S[i]+S[j])/2; poly,_=split(poly,n,w)
                    if poly is None: break
                    planes.append((n,w))
                if poly is None: continue
                normal=np.cross((t[1]-t[0])/scale,(t[2]-t[0])/scale)
                for n,w in planes:
                    # 눌러 둔 좌표에서도 줄의 폭이 고르게 한다.
                    poly,edge=split(poly,n,w-self.line*np.linalg.norm(n/scale)**-1)
                    if edge is not None: found.append((i,edge/scale,normal,True))
                    if poly is None: break
                if poly is not None: found.append((i,poly/scale,normal,False))
        mean=np.zeros((k,3))
        for i,p,n,line in found:
            a=sum(np.linalg.norm(np.cross(p[q]-p[0],p[q+1]-p[0])) for q in range(1,len(p)-1)); mean[i]+=n/max(np.linalg.norm(n),1e-9)*a
        mean/=np.maximum(np.linalg.norm(mean,axis=1),1e-9)[:,None]
        for i,p,n,line in found:
            n=n/max(np.linalg.norm(n),1e-9)
            if n@mean[i]<.2: use=n
            else: use=mean[i]
            base=len(self.at); self.at+=[tuple(q) for q in p]; self.faces.append(list(range(base,base+len(p)))); self.color.append(paint(i,S[i]/scale,use,n,p,line)); self.bone.append(bone); self.normal[len(self.faces)-1]=use
    line=.0055
    width=.011
    def thing(self):
        m=bpy.data.meshes.new(self.name); m.from_pydata([(x,-z,y) for x,y,z in self.at],[],self.faces)
        mat=bpy.data.materials.get("Plain") or bpy.data.materials.new("Plain"); mat.use_nodes=True
        next(n for n in mat.node_tree.nodes if n.type=="BSDF_PRINCIPLED").inputs["Base Color"].default_value=(1,1,1,1); m.materials.append(mat)
        c=m.color_attributes.new("Color","FLOAT_COLOR","CORNER"); flat=np.concatenate([np.c_[x,np.ones(len(x))] for x in self.color]).astype("f4"); c.data.foreach_set("color",flat.ravel()); m.color_attributes.active_color=c
        if self.normal:
            m.normals_split_custom_set([(x,-z,y) for i,f in enumerate(self.faces) for x,y,z in [self.normal[i] if i in self.normal else (m.polygons[i].normal[0],m.polygons[i].normal[2],-m.polygons[i].normal[1])] for _ in f])
        o=bpy.data.objects.new(self.name,m); bpy.context.collection.objects.link(o)
        for b in sorted(set(self.bone)):
            o.vertex_groups.new(name=b).add(sorted({v for f,n in zip(self.faces,self.bone) if n==b for v in f}),1,"REPLACE")
        return o
def gem(at,way,long,wide,sides=6,seed=0,tip=.38,foot=.30):
    """양 끝이 뾰족한 결정. at이 뿌리이고 way로 뻗는다."""
    r=np.random.default_rng(seed); way=np.array(way,float); way/=np.linalg.norm(way); u=np.cross(way,(.31,.2,.93)); u/=np.linalg.norm(u); w=np.cross(way,u); at=np.array(at,float); pts=[at-way*long*.12*(foot>0),at+way*long]
    for t,k in((foot*.55,.72),(foot+.08,1),(1-tip,.86)):
        for i in range(sides):
            a=(i+r.uniform(-.16,.16))/sides*math.tau; pts.append(at+way*long*(t+r.uniform(-.03,.03))+(u*math.cos(a)+w*math.sin(a))*wide*k*r.uniform(.9,1.08))
    b=bmesh.new(); [b.verts.new(p) for p in pts]; bmesh.ops.convex_hull(b,input=b.verts[:]); bmesh.ops.delete(b,geom=[v for v in b.verts if not v.link_faces],context="VERTS"); bmesh.ops.dissolve_limit(b,angle_limit=math.radians(7),verts=b.verts[:],edges=b.edges[:]); return b
KEY=np.array([-.42,.62,-.66]); KEY/=np.linalg.norm(KEY)
def pit(c,n,p,col):
    """빈 배의 속은 짙은 보라이고, 핵과 눈의 금빛이 비친다."""
    near=lambda q:np.linalg.norm((q-CORE)/[1,.8,1],axis=-1); d=near(p)
    t=1. if near(c)<.74 and np.dot(CORE-c,n)>.05 else 0.
    return tint(col,VIOLET[None],t*.96)+rgb(0xC8642A)[None]*(t*np.clip(1-d/.70,0,1)**2*.55)[:,None]
VIOLET=rgb(0x24125E)
def socket(seed):
    r=np.random.default_rng(seed).uniform(.75,1.5,400); at=np.array(BONES["Eye"][1])
    def paint(i,mid,n,true,p,line): return VIOLET[None]*(2.6 if line else r[i])+rgb(0xC8742A)[None]*(np.clip(1-np.linalg.norm(p-at,axis=1)/.24,0,1)**2*.5)[:,None]
    return paint
def pane(seed,dark=0.0):
    """단면의 색. 칸마다 파랑의 깊이가 다르고 한쪽 끝이 하늘색으로 맑아진다."""
    many=np.random.default_rng(seed); deep=many.permutation(np.linspace(0,1,400)); way=many.normal(size=(400,3)); lit=many.uniform(0,1,400)
    def paint(i,mid,n,true,p,line):
        light=.86+.30*max(n@KEY,-.6)
        if line: col=np.repeat(LINE[None]*(.75+.25*light),len(p),0)
        else:
            w=way[i]-n*(way[i]@n); w/=np.linalg.norm(w); g=np.clip((p-mid)@w/.30*.5+.5,0,1)
            a=tint(DEEP,BLUE,deep[i]*1.15); hi=tint(AZURE,CYAN,lit[i]*1.5-.35); col=tint(a[None],hi[None],(g**1.6*(.25+.85*lit[i]))[:,None])*light
        return pit(p.mean(0),true,p,tint(col,NAVY[None],dark))
    return paint
def crystal(dark=0.0,seed=0):
    """수정의 색. 면마다 짙은 파랑에서 하늘색까지 다르고, 면 안에서도 한쪽으로 밝아진다."""
    r=np.random.default_rng(seed)
    def paint(c,n,p,line):
        if line: col=np.repeat(tint(AZURE,LINE,.55+.45*n[1])[None],len(p),0)
        else:
            t=r.uniform(0,1); way=r.normal(size=3); way/=np.linalg.norm(way); g=(p-c)@way; g=g/max(np.abs(g).max(),1e-6)*.5+.5
            a=tint(DEEP,BLUE,.35+.9*t+.3*n[1]); hi=tint(AZURE,CYAN,r.uniform(-.35,.95)); col=tint(a[None],hi[None],(g**1.8*r.uniform(.15,1.0)+.16*max(n[1],0))[:,None])
        col=tint(col,(NAVY*(1.9 if line else .8))[None],dark)
        return col
    return paint
def golden(seed):
    r=np.random.default_rng(seed)
    def paint(c,n,p,line):
        if line: return np.repeat(GOLD[3][None],len(p),0)
        way=r.normal(size=3); g=(p-c)@way; g=g/max(np.abs(g).max(),1e-6)*.5+.5; return tint(tint(GOLD[0],GOLD[1],r.uniform(.2,1.2)+.3*n[1])[None],GOLD[2][None],(g*r.uniform(.3,1))[:,None])
    return paint
def shadow(all_,o):
    """덩어리끼리 가린 곳을 어둡게 한다."""
    co=np.array([l for f in o.faces for l in [o.at[i] for i in f]]); nor=[]
    for f in o.faces:
        p=np.array([o.at[i] for i in f]); n=np.zeros(3)
        for i in range(len(p)): n+=np.cross(p[i],p[(i+1)%len(p)])
        nor+=[n/max(np.linalg.norm(n),1e-9)]*len(f)
    nor=np.array(nor); dark=np.ones(len(co))
    for far in(.08,.20):
        q=((co+nor*far-LO)/STEP).round().astype(int); ok=((q>=0)&(q<SIZE)).all(1); q=np.clip(q,0,SIZE-1); d=np.where(ok,all_[q[:,0],q[:,1],q[:,2]],far); dark-=.34*np.clip(1-d/far,0,1.2)
    dark=np.clip(dark,.38,1); i=0
    for k,f in enumerate(o.faces): o.color[k]=o.color[k]*dark[i:i+len(f),None]; i+=len(f)
def build(out):
    d=parts(); body=Heap("Golem"); every=np.minimum.reduce(list(d.values()))
    for i,(n,v) in enumerate(d.items()):
        long=n[:4] in("Fore","Shin") or n[:5]=="Thigh"; body.cells(facet(n,v),{"Spine":"Hips","Socket":"Head"}.get(n,n),socket(i) if n=="Socket" else pane(i,.7 if n=="Spine" else 0),.30 if n[:4]=="Fore" else {"Chest":.33,"Hips":.27,"Head":.25,"Socket":.17}.get(n,.25 if n[:4]!="Foot" else .2),.42 if n[:4]=="Fore" else .6 if long else 1,60+i)
    def root(bone,at,way):
        """결정의 뿌리를 몸속으로 밀어 넣는다."""
        f=d[bone]; at=np.array(at,float); way=np.array(way,float); way/=np.linalg.norm(way)
        near=np.argwhere(f<-.05)*STEP+LO; line=near-at; far=line@way; off=np.linalg.norm(line-far[:,None]*way,axis=1); k=np.argmin(off*1.0+np.abs(far)*.35); return near[k]
    spikes=[("Chest",(-.42,1.45,.30),(-.45,1,.25),.85,.15),("Chest",(.40,1.45,.34),(.35,1,.35),.72,.14),("Chest",(.0,1.35,.55),(.05,.75,.75),.62,.13),("Chest",(-.40,1.05,.66),(-.35,.35,.9),.5,.11),("Chest",(.42,1.0,.66),(.4,.3,.9),.5,.11),("Chest",(0,.85,.72),(0,.1,1),.42,.10),("Chest",(.70,1.38,.05),(.75,.8,-.05),.42,.09)]
    for s,e in((1,"R"),(-1,"L")):
        spikes+=[("Arm"+e,(s*1.12,1.35,.08),(s*.45,1,.05),.62 if s>0 else .5,.13),("Arm"+e,(s*1.18,1.18,-.20),(s*.5,.5,-.8),.30,.075),("Fore"+e,(s*1.98,-.15,.10),(s*.55,1,.25),.75,.10),("Fore"+e,(s*1.62,.75,.28),(s*.2,.7,.8),.5,.10),("Fore"+e,(s*1.35,-.45,-.05),(-s*.5,-1,-.1),.42,.07),("Thigh"+e,(s*.72,-.35,.05),(s*.7,.75,.2),.40,.09),("Shin"+e,(s*.72,-1.0,.10),(s*.8,.7,.3),.42,.08),
                 ("Foot"+e,(s*.42,-1.60,-.32),(-s*.15,.55,-.8),.34,.09),("Foot"+e,(s*.60,-1.62,-.36),(.05*s,.28,-1),.42,.10),("Foot"+e,(s*.78,-1.62,-.25),(s*.6,.3,-.8),.36,.085)]
    for i,(bone,at,way,long,wide) in enumerate(spikes): body.add(gem(root(bone,at,way),way,long,wide,seed=i,foot=.1),bone,crystal(.80,100+i))
    for i,(n,long,wide) in enumerate((("Shard1",.26,.075),("Shard2",.30,.085),("Shard3",.22,.07))):
        at=np.array(BONES[n][1]); w=np.array([.2*(i-1),1,.1]); body.add(gem(at-w*long*.45,w,long,wide,seed=50+i),n,crystal(.45,150+i))
    shadow(every,body)
    horn=Heap("GolemHorn"); horn.width=.008
    horn.add(gem((-.06,1.50,-.80),(-.10,1,-.16),1.12,.215,seed=7,tip=.42,foot=.28),"Head",golden(1))
    core=Heap("GolemCore"); core.width=.008
    core.add(gem((-.30,.62,-.70),(.05,1,-.1),.34,.085,seed=8,tip=.45,foot=.45),"Chest",golden(2))
    core.add(gem(CORE-[.03,.23,0],(.15,1,.05),.47,.215,sides=7,seed=9,tip=.32,foot=.30),"Core",golden(3))
    b=bmesh.new(); bmesh.ops.create_icosphere(b,subdivisions=3,radius=.07); bmesh.ops.translate(b,verts=b.verts[:],vec=BONES["Eye"][1]); core.width=0
    core.add(b,"Eye",lambda c,n,p,line:np.repeat(GOLD[3][None],len(p),0))
    # 이펙트와 소품에 쓰는 결정. 한 변이 1인 상자를 채운다.
    bits=[]
    for name,paint in(("Splinter",crystal(.12,31)),("GoldSplinter",golden(32))):
        x=Heap(name); x.width=.03; x.add(gem((0,-.5,0),(0,1,0),1,.46,seed=33,tip=.36,foot=.24),"",paint); p=np.array(x.at); p-=(p.max(0)+p.min(0))/2; p/=np.ptp(p,axis=0)*1.002; x.at=[tuple(q) for q in p]; x.bone=[]; bits.append(x.thing())
    things=[h.thing() for h in(body,horn,core)]
    data=bpy.data.armatures.new("Skeleton"); rig=bpy.data.objects.new("Skeleton",data); bpy.context.collection.objects.link(rig); bpy.context.view_layer.objects.active=rig; bpy.ops.object.mode_set(mode="EDIT")
    for n,(parent,(x,y,z)) in BONES.items():
        e=data.edit_bones.new(n); e.head=Vector((x,-z,y)); e.tail=e.head+Vector((0,.05,0)); e.parent=data.edit_bones[parent] if parent else None
    bpy.ops.object.mode_set(mode="OBJECT")
    for o in things: o.parent=rig; o.modifiers.new("Skeleton","ARMATURE").object=rig
    bpy.ops.export_scene.gltf(filepath=out,export_format="GLB",export_yup=True,export_animations=False,export_vertex_color="ACTIVE",export_all_vertex_colors=False,export_active_vertex_color_when_no_material=True)
    return {o.name:sum(len(p.vertices)-2 for p in o.data.polygons) for o in things+bits}
bpy.ops.wm.read_factory_settings(use_empty=True)
print(build(HERE+"golem.glb"))
