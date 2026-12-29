// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::agent_comment_reply_source_block
// Address: 0x1051fc644; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsd3o7nXBhynO_6thread32agent_comment_reply_source_block(struct_98 *a0,unsigned long a1,unsigned long a2,unsigned long a3,long a4,unsigned long a5) // return-dupe x7
{
  unsigned long v1; // stack - 0x3300 | x25
  unsigned int v2; // stack - 0x32f8 | w8
  unsigned int v3; // stack - 0x3310 | w8
  long v4; // stack - 0x3348 | x25
  unsigned long v5; // d0 | stack - 0x33d0
  char v6 [16]; // q1 | stack - 0x32e0 | stack - 0x90
  long v7 [64]; // stack - 0x3260
  unsigned long v8 [499]; // stack - 0x2ff8
  int v9; // w0
  unsigned long v10; // stack - 0x3300 | x0 | x1 | x23 | x25
  unsigned long v11; // x0 | x24
  unsigned long v12; // x1 | x10 | x23
  long v13; // x19 | x26 | x9
  unsigned __int128 v14; // x1:x0
  unsigned long v15; // q0 | stack - 0x33c8
  unsigned long v16; // d1 | stack - 0x33c0
  unsigned long v17; // q1 | stack - 0x33b8
  unsigned long v18; // d2 | stack - 0x33b0
  unsigned long v19; // q2 | stack - 0x33a8
  unsigned long v20; // d3 | stack - 0x33a0
  unsigned long v21; // q3 | stack - 0x3398
  char v22 [16]; // q0 | stack - 0x3390
  unsigned long v23; // d1 | stack - 0x3380
  unsigned long v24; // q1 | stack - 0x3378
  unsigned long v25; // d2 | stack - 0x3370
  unsigned long v26; // q2 | stack - 0x3368
  unsigned long v27; // d3 | stack - 0x3360
  unsigned long v28; // q3 | stack - 0x3358
  long v29; // stack - 0x3340 | stack - 0x33e8 | x10 | x8
  unsigned long v30; // stack - 0x3338 | stack - 0x33d8 | x1 | x9
  unsigned long v31; // stack - 0x3330 | stack - 0x33e0 | x2 | x9
  unsigned long v32; // stack - 0x3328 | stack - 0x33f0 | x0 | x9
  unsigned long *v33; // stack - 0x3320 | x8
  unsigned int v34; // stack - 0x330c
  long v35; // stack - 0x3308 | x0
  unsigned long v36; // stack - 0x3300 | x11 | x25
  unsigned int v37; // stack - 0x32f8 | w8
  unsigned int v38; // stack - 0x32f4
  char v39 [16]; // q0 | stack - 0x32f0 | stack - 0xa0
  long v40; // stack - 0x32d0 | stack - 0x80 | x12 | x9
  unsigned char v41; // stack - 0x32c8 | w12
  unsigned int v42; // stack - 0x32c7 | stack - 0xa5 | stack - 0xa8 | w13 | w9
  undefined3 v43; // stack - 0x32c3 | stack - 0xa4
  unsigned long v44; // stack - 0x3060
  unsigned long v45; // stack - 0x2060
  unsigned long v46; // stack - 0x1060
  unsigned long v47; // stack - 0xf0 | x8
  long v48; // stack - 0xe8 | x8
  unsigned long v49; // stack - 0xe0
  unsigned long v50; // stack - 0xd8
  unsigned long v51; // stack - 0xd0
  undefined3 v52; // stack - 0x32c3 | stack - 0xa4
  char v53 [16]; // d0 | q0 | stack - 0x32f0 | stack - 0x98 | stack - 0xa0
  char v54 [16]; // d1 | q1 | stack - 0x32e0 | stack - 0x88 | stack - 0x90
  long v55; // stack - 0x32d0 | stack - 0x80 | x12 | x9
  
  v46 = 0;
  v45 = 0;
  v44 = 0;
  if (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17anchor_is_visible(a1,a3) & 1) {
    v14 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(a1,a3);
    v12 = SUB168(v14,8);
    if (SUB168(v14,0) & 1) {
      __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot31turn_boundaries_rev_from_offset(&v3,a2,v12);
      __RNCNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB7_14ThreadSnapshot31turn_boundaries_rev_from_offset0B9_(&v4,&v3);
      v2 = v37;
      if (v4 == -1) {
        a0->field_0x0 = -1;
        if (v37) {
          v13 = 0;
          v37 = 0;
          do {
            if (v6[v13] != '\xff')
              (**(void **)(*(long *)((long)v7 + v13) + 0x20))(*(unsigned long *)((long)v7 + v13 + 0x18),*(unsigned long *)((long)v7 + v13 + 8),*(unsigned long *)((long)v7 + v13 + 0x10));
            if (*(unsigned long *)((long)v8 + v13) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v8 + v13))
              (**(void **)(*(long *)((long)v8 + v13 + 8) + 0x20))(*(unsigned long *)((long)v8 + v13 + 0x20),*(unsigned long *)((long)v8 + v13 + 0x10),*(unsigned long *)((long)v8 + v13 + 0x18));
            v13 += 800;
          } while (v2 * 800UL - v13);
        }
        if (v47 == 0xffffffffffffffff || v47 <= 1)
          return;
        (**(void **)(v48 + 0x20))(v51,v49,v50);
        return;
      }
      v5 = *v33;
      v15 = v33[1];
      v16 = v33[2];
      v17 = v33[3];
      v18 = v33[4];
      v19 = v33[5];
      v20 = v33[6];
      v21 = v33[7];
      *(unsigned __int128 *)v22 = *(char (*)[16])&v33[8];
      v23 = v33[10];
      v24 = v33[0xb];
      v25 = v33[0xc];
      v26 = v33[0xd];
      v27 = v33[0xe];
      v28 = v33[0xf];
      if (v37) {
        v13 = 0;
        v37 = 0;
        do {
          if (v6[v13] != '\xff')
            (**(void **)(*(long *)((long)v7 + v13) + 0x20))(*(unsigned long *)((long)v7 + v13 + 0x18),*(unsigned long *)((long)v7 + v13 + 8),*(unsigned long *)((long)v7 + v13 + 0x10));
          if (*(unsigned long *)((long)v8 + v13) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v8 + v13))
            (**(void **)(*(long *)((long)v8 + v13 + 8) + 0x20))(*(unsigned long *)((long)v8 + v13 + 0x20),*(unsigned long *)((long)v8 + v13 + 0x10),*(unsigned long *)((long)v8 + v13 + 0x18));
          v13 += 800;
        } while (v2 * 800UL - v13);
      }
      if (v47 != 0xffffffffffffffff && 1 < v47)
        (**(void **)(v48 + 0x20))(v51,v49,v50);
      if (v4 != 1) {
        a0->field_0x0 = -1;
        if (!v4)
          return;
        (**(void **)(v29 + 0x20))(v32,v30,v31);
        return;
      }
      __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot10turn_range(&v3,a2,&v5);
      if (v3 & 1) {
        v1 = v36;
        v10 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1);
        if (v1 <= v10)
          v10 = v1;
        v11 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot19floor_char_boundary(a1,v10);
        v10 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1);
        if (v12 <= v10)
          v10 = v12;
        if (((__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17line_start_offset(a1,v10) == v12) && (v9 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,v12,0x1090f9f9a,0xf), v12 + 0xf <= v11)) && (v9)) {
          __RNvNtCsd3o7nXBhynO_6thread13comment_reply14parse_block_at(&v3,a1,v12,v11);
          v13 = CONCAT44(v34,v3);
          if (v13 != -1) {
            v12 = CONCAT44(v38,v37);
            memcpy(&v53,&v39,0x10);
            memcpy(&v54,&v6,0x10);
            v55 = v40;
            v52 = v43;
            *(unsigned long *)v53 = SUB168(*(unsigned __int128 *)v39,0); // branch-flip
            *(unsigned long *)&v53[8] = SUB168(*(unsigned __int128 *)v39,8);
            *(unsigned long *)v54 = SUB168(*(unsigned __int128 *)v6,0);
            *(unsigned long *)&v54[8] = SUB168(*(unsigned __int128 *)v6,8);
            if (v41 & 1) {
              a0->field_0x0 = v13;
              a0->field_0x8 = v35;
              a0->field_0x10 = v36;
              a0->field_0x18 = v12;
              a0->field_0x20 = *(unsigned long *)v53;
              a0->field_0x28 = *(unsigned long *)&v53[8];
              a0->field_0x30 = *(unsigned long *)v54;
              a0->field_0x38 = *(unsigned long *)&v54[8];
              a0->field_0x40 = v40;
              a0->field_0x48 = 1;
            }
            else {
              if (((a4 != 1) || (a5 <= v12)) || (v1 < a5)) {
                a0->field_0x0 = -1;
                if (!v13)
                  return;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v13 * 0x18,8);
                return;
              }
              a0->field_0x0 = v13;
              a0->field_0x8 = v35;
              a0->field_0x10 = v36;
              a0->field_0x18 = v12;
              a0->field_0x20 = *(unsigned long *)v53;
              a0->field_0x28 = *(unsigned long *)&v53[8];
              a0->field_0x30 = *(unsigned long *)v54;
              a0->field_0x38 = *(unsigned long *)&v54[8];
              a0->field_0x40 = v40;
              a0->field_0x48 = 0;
            }
            *(unsigned int *)a0->field_0x49 = v42;
            a0->field_0x4c = CONCAT31(v43,((char *)&v42)[3]);
            return;
          }
        }
      }
    }
  }
  a0->field_0x0 = -1;
  return;
}
