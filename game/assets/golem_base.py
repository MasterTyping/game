"""받은 모형에서 golem.py가 쓸 겉면만 남긴다. blender --background --python golem_base.py -- <받은 모형.glb>

원본(57MB)은 저장소에 없다. 출처는 CREDITS.md에 있다."""
import bpy,os,sys,numpy as np
import openvdb as vdb
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=sys.argv[-1])
V=[];T=[];n=0
for x in [x for x in bpy.data.objects if x.type=='MESH']:
    me=x.data; v=np.empty(len(me.vertices)*3); me.vertices.foreach_get('co',v); v=v.reshape(-1,3); M=np.array(x.matrix_world); v=v@M[:3,:3].T+M[:3,3]
    me.calc_loop_triangles(); t=np.empty(len(me.loop_triangles)*3,int); me.loop_triangles.foreach_get('vertices',t)
    V.append(v);T.append(t.reshape(-1,3)+n);n+=len(v)
# 앞이 -y가 되게 돌리고 발을 바닥에 놓는다.
V=np.concatenate(V);T=np.concatenate(T); V=np.c_[V[:,1],-V[:,0],V[:,2]]; V[:,2]-=V[:,2].min()
# 안으로 줄였다가 다시 부풀려 가는 가시와 손가락을 걷어 낸다.
STEP,THIN=.004,.026
def level(v,t,q): return vdb.FloatGrid.createLevelSetFromPolygons(v.astype('f4'),triangles=t.astype('u4'),quads=q.astype('u4'),transform=vdb.createLinearTransform(STEP),halfWidth=THIN/STEP+3)
p,_,q=level(V,T,np.zeros((0,4))).convertToPolygons(isovalue=-THIN); p,_,q=level(p,np.zeros((0,3)),q).convertToPolygons(isovalue=THIN)
m=bpy.data.meshes.new('base'); m.from_pydata(p.tolist(),[],q.tolist()); o=bpy.data.objects.new('base',m); bpy.context.collection.objects.link(o)
k=o.modifiers.new('d','DECIMATE'); k.ratio=24000/(2*len(q)); m=bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get())); m.calc_loop_triangles()
np.savez_compressed(os.path.dirname(os.path.abspath(__file__))+'/golem_base.npz',V=np.array([v.co for v in m.vertices],'f4'),T=np.array([t.vertices for t in m.loop_triangles],'u4'))
