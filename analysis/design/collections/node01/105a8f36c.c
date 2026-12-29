// Generated c pseudocode; not original source.
// Address: 0x105a8f36c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6insertB1e_(unsigned long a0,long *a1,long a2) // return-dupe x3
{
  unsigned int v1; // s0 | w10 | w20
  unsigned long *v2; // x11 | x24
  unsigned long v3; // x10
  unsigned int v4; // w9
  unsigned char v5; // stack - 0xa4 | w10 | w11 | w13
  unsigned int v6; // w8
  unsigned int v7; // w21
  undefined5 v8; // tmp
  unsigned long v9; // d0 | stack - 0x90 | x26
  unsigned long v10; // stack - 0x88 | x20
  char (*v11)[16]; // stack - 0x80 | x0 | x24 | x9
  long *v12; // x0 | x11 | x22 | x8
  char (*v13)[16]; // x0 | x24
  unsigned char *v14; // x9
  long *v15; // x10 | x11 | x13 | x14 | x16 | x19 | x22 | x8 | x9
  long v16; // d1 | x10 | x23
  unsigned long v17; // d0 | stack - 0x90 | x10 | x12 | x26
  long *v18; // x10 | x11 | x13 | x22 | x8
  unsigned int v19; // w10 | w11 | w27 | w9
  long *v20; // x10 | x11 | x13 | x14 | x16 | x22 | x8 | x9
  long v21; // d1 | q1 | x12 | x9
  long v22; // q1 | x13
  long *v23; // x10 | x11 | x13 | x14 | x16 | x22 | x8 | x9
  long *v24; // x13 | x14 | x16
  unsigned long v25; // stack - 0x88 | x20
  unsigned long *v26; // x11 | x24
  unsigned long v27; // q0 | x25
  char v28 [16]; // d0 | q0
  char v29; // h0
  char v30; // s0
  char v31; // s0
  void *v32; // stack - 0x78
  unsigned long *v33; // stack - 0x70 | x9
  void *v34; // stack - 0x68
  
  v27 = *a1;
  v19 = (unsigned int)(v27 >> 0x20) ^ ((unsigned int)((int)v27 * 0x27220a95) >> 0x1b | (int)v27 * -0x1bbead60);
  v14 = (unsigned char *)&a1[1];
  v5 = *v14;
  v19 = (unsigned int)v5 ^ (v19 * 0x27220a95 >> 0x1b | v19 * -0x1bbead60);
  v19 = v19 * 0x27220a95 >> 0x1b | v19 * -0x1bbead60;
  if (v5 != 1) { // branch-flip
    v19 = (v19 * 0x27220a95 >> 0x1b | v19 * -0x1bbead60) ^ 0x14;
    v19 = v19 * 0x27220a95 >> 0x1b | v19 * -0x1bbead60;
    v19 = *(unsigned int *)((long)a1 + 9) ^ (v19 * 0x27220a95 >> 0x1b | v19 * -0x1bbead60);
    v19 = *(unsigned int *)((long)a1 + 0xd) ^ (v19 * 0x27220a95 >> 0x1b | v19 * -0x1bbead60);
    v16 = 0x11;
    v21 = 0xd;
    v22 = 9;
  }
  else {
    v19 = *(unsigned int *)((long)a1 + 9) ^ (v19 * 0x27220a95 >> 0x1b | v19 * -0x1bbead60);
    v16 = 0xd;
    v21 = 9;
    v22 = 5;
  }
  v19 = *(unsigned int *)&v14[v22] ^ (v19 * 0x27220a95 >> 0x1b | v19 * -0x1bbead60);
  v19 = *(unsigned int *)&v14[v21] ^ (v19 * 0x27220a95 >> 0x1b | v19 * -0x1bbead60);
  v7 = (*(unsigned int *)&v14[v16] ^ (v19 * 0x27220a95 >> 0x1b | v19 * -0x1bbead60)) * 0x27220a95;
  v12 = (long *)__RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_5btree11BTreeNodeIdNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB1I_(a0);
  v19 = 0;
  v16 = 0;
  while (!*v12) {
    v6 = 1 << (unsigned long)(v7 >> (unsigned long)(v19 & 0x1f) & 0x1f);
    v4 = *(unsigned int *)&v12[0x22];
    v1 = v4 & v6 - 1;
    v29 = POPCOUNT((char)(v1 >> 8));
    v30 = POPCOUNT((char)(v1 >> 0x10));
    v31 = POPCOUNT((char)(v1 >> 0x18));
    v8 = CONCAT41(CONCAT13(v31,CONCAT12(v30,CONCAT11(v29,POPCOUNT((char)v1)))) >> 8,POPCOUNT((char)v1) + v29 + v30 + v31);
    v17 = v8;
    v15 = &v12[v17];
    if (!(v4 & v6)) {
      *(unsigned int *)&v12[0x22] = v4 | v6;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8);
      if (v13) { // branch-flip
        *(unsigned long *)&v28[8] = 1;
        *(unsigned long *)v28 = 1;
        *v13 = *(unsigned __int128 *)v28;
        *(unsigned long *)v13[1] = 1;
        *(unsigned long *)&v13[0xd][8] = 0;
        v1 = *(unsigned int *)&v12[1];
        v25 = v1;
        v9 = v17;
        if ((unsigned int)v8 <= v1) {
          if (v1 == 0x20) {
            v11 = v13;
            __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueordered parent tracking is not enabled for this treeinternal error: entered unreachable code: stack frames must be internal nodesBTreeCursor::start called before initializationparent tracking is not enabled for this treeinternal error: entered unreachable code: prev() ascent should land on internal nodesinternal error: entered unreachable code: depth alignment should have synced internal/leaf stateinternal error: entered unreachable code: loop above ensures top is a leaf with itemsRightBTreeNodeIdinternal error: entered unreachable code: nested siblings descend from internal nodesOverlappingIndicesassertion failed: match track_edge_idx {\n    LeftOrRight::Left(idx) => idx <= old_left_len,\n    LeftOrRight::Right(idx) => idx <= right_len,\n}assertion failed: new_left_len <= CAPACITYassertion failed: edge.height == self.node.height - 1range start and end are equal and excluded in BTreeSetrange start is greater than range end in BTreeMaprange start is greater than range end in BTreeSetassertion failed: self.height > 0assertion failed: src.len() == dst.len()internal error: entered unreachable codeassertion failed: len > 0assertion failed: old_right_len + count <= CAPACITYassertion failed: old_left_len >= countassertion failed: old_left_len + count <= CAPACITYassertion failed: old_right_len >= countinternal error: entered unreachable code: empty internal nodeassertion failed: idx < CAPACITYassertion failed: edge.height == self.height - 1",0x2b,&v11,0x10992e548,s_10992f4e0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          memmove(&v15[3],&v15[2],(v25 - v17) * 8);
          v15[2] = (long)v13;
          *(unsigned int *)&v12[1] = v1 + 1;
          goto label_105a8f45c;
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x128);
      }
      v11 = (char (*)[16])&v9;
      v32 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v33 = &v10;
      v34 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v10 = v25;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10943603c,&v11,s_10993bc78);
      a1 = v15;
      __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE15split_leaf_nodeB1e_(v12,a1,a2,v7,v16); // return-dupe, tail-call
      return;
    }
label_105a8f45c:
    v12 = (long *)__RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_5btree11BTreeNodeIdNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB1I_(&v15[2]);
    v16 += 1;
    v19 += 5;
  }
  if (*v12 != 1) {
    v15 = (long *)v12[2];
    v16 = v12[3];
    if (v16) {
      v21 = v16 * 0x30;
      v18 = v15; // branch-flip
      if (v5 & 1) {
        v20 = v15;
        do {
          v23 = &v20[6];
          if (((*v20 == v27) && (*(char *)&v18[1])) && (*(long *)((long)v18 + 0x11) == *(long *)((long)a1 + 0x11) && *(long *)((long)v18 + 9) == *(long *)((long)a1 + 9))) {
label_105a8f72c:
            v18[4] = a2;
            return;
          }
          v21 -= 0x30;
          v18 = v23;
          v20 = v23;
        } while (v21);
      }
      else {
        v20 = v15;
        do {
          v23 = &v20[6];
          if (((*v20 == v27) && (!(*(unsigned char *)&v18[1] & 1))) && ((*(long *)((long)v18 + 9) == *(long *)((long)a1 + 9) && *(long *)((long)v18 + 0x11) == *(long *)((long)a1 + 0x11)) && *(int *)((long)v18 + 0x19) == *(int *)((long)a1 + 0x19))) goto label_105a8f72c;
          v21 -= 0x30;
          v18 = v23;
          v20 = v23;
        } while (v21);
      }
    }
    if (v16 == v12[1]) {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(&v12[1]);
      v15 = (long *)v12[2];
    }
    v27 = a1[1];
    v21 = a1[2];
    v22 = a1[3];
    v15 = &v15[v16 * 6];
    *v15 = *a1;
    v15[1] = v27;
    v15[2] = v21;
    v15[3] = v22;
    v15[4] = a2;
    *(unsigned int *)&v15[5] = v7;
    v12[3] = v16 + 1;
    return;
  }
  v18 = &v12[1];
  v17 = v12[0x19];
  v26 = (unsigned long *)&v12[2];
  v15 = v18;
  if (5 <= v17)
    v15 = (long *)*v18;
  v21 = 200;
  v2 = (unsigned long *)&v12[0x19];
  if (5 <= v17) {
    v21 = 0x10;
    v2 = v26;
  }
  if (*(long *)((long)v12 + v21)) {
    v21 = *(long *)((long)v12 + v21) * 0x30;
    v20 = v15; // branch-flip
    if (v5 & 1) {
      v23 = v15;
      do {
        v24 = &v23[6];
        if (((*v23 == v27) && (*(char *)&v20[1])) && (*(long *)((long)v20 + 0x11) == *(long *)((long)a1 + 0x11) && *(long *)((long)v20 + 9) == *(long *)((long)a1 + 9))) {
label_105a8f66c:
          v20[4] = a2;
          return;
        }
        v21 -= 0x30;
        v20 = v24;
        v23 = v24;
      } while (v21);
    }
    else {
      v23 = v15;
      do {
        v24 = &v23[6];
        if (((*v23 == v27) && (!(*(unsigned char *)&v20[1] & 1))) && ((*(long *)((long)v20 + 9) == *(long *)((long)a1 + 9) && *(long *)((long)v20 + 0x11) == *(long *)((long)a1 + 0x11)) && *(int *)((long)v20 + 0x19) == *(int *)((long)a1 + 0x19))) goto label_105a8f66c;
        v21 -= 0x30;
        v20 = v24;
        v23 = v24;
      } while (v21);
    }
  }
  if ((v17 <= 4) || (*v26 <= 0x1f)) {
    if (5 <= v17) { // branch-flip
      v3 = v17;
      v17 = *v26;
    }
    else {
      v3 = 4;
    }
    if (v17 != v3) // branch-flip
      v26 = v2;
    else {
      __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtBL_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1O_9MapValuesNtNtB1Q_7storage16StorageAllocatorEEj4_E21reserve_one_uncheckedB1Q_(v18);
      v15 = (long *)*v18;
      v17 = *v26;
    }
    v15 = &v15[v17 * 6];
    v27 = a1[1];
    v16 = a1[2];
    v21 = a1[3];
    *v15 = *a1;
    v15[1] = v27;
    v15[2] = v16;
    v15[3] = v21;
    v15[4] = a2;
    *(unsigned int *)&v15[5] = v7;
    *v26 = *v26 + 1;
    return;
  }
  __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE15split_leaf_nodeB1e_(v12,a1,a2,v7,v16);
  return;
}
