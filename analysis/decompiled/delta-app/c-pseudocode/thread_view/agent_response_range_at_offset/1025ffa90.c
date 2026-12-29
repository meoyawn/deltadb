// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::agent_response_range_at_offset
// Address: 0x1025ffa90; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8IpwkmZUuEM_11thread_view30agent_response_range_at_offset(unsigned long *a0,unsigned long a1,unsigned long a2)
{
  unsigned int v1; // stack - 0x32b8 | w8
  char v2 [1104]; // stack - 0x3758
  unsigned int v3 [2]; // stack - 0x32d0 | w8
  long v4; // stack - 0x3308 | x26
  char v5 [128]; // stack - 0x32a0
  long v6 [56]; // stack - 0x3220
  unsigned long v7 [491]; // stack - 0x2fb8
  long v8; // x19 | x27
  long v9; // stack - 0x3300 | x25
  unsigned long v10; // stack - 0x32f8 | stack - 0x3760 | x1 | x9
  unsigned long v11; // stack - 0x32f0 | stack - 0x3768 | x2 | x8
  unsigned long v12; // stack - 0x32e8 | x23
  unsigned long v13; // stack - 0x32e0 | x24
  unsigned long v14; // stack - 0x32c8 | x8
  unsigned long v15; // stack - 0x32c0 | x9
  unsigned int v16; // stack - 0x32b8 | w8
  unsigned long v17; // stack - 0x3060
  unsigned long v18; // stack - 0x2060
  unsigned long v19; // stack - 0x1060
  unsigned long v20; // stack - 0xb0 | x8
  long v21; // stack - 0xa8 | x8
  unsigned long v22; // stack - 0xa0
  unsigned long v23; // stack - 0x98
  unsigned long v24; // stack - 0x90
  
  v19 = 0;
  v18 = 0;
  v17 = 0;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v2,a1);
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot31turn_boundaries_rev_from_offset(v3,v2,a2);
  __RNCNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB7_14ThreadSnapshot31turn_boundaries_rev_from_offset0Cs8IpwkmZUuEM_11thread_view(&v4,v3);
  v1 = v16;
  if (v4 != -1) { // branch-flip
    if (v16) {
      v8 = 0;
      v16 = 0;
      do {
        if (v5[v8] != '\xff')
          (**(void **)(*(long *)((long)v6 + v8) + 0x20))(*(unsigned long *)((long)v6 + v8 + 0x18),*(unsigned long *)((long)v6 + v8 + 8),*(unsigned long *)((long)v6 + v8 + 0x10));
        if (*(unsigned long *)((long)v7 + v8) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v7 + v8))
          (**(void **)(*(long *)((long)v7 + v8 + 8) + 0x20))(*(unsigned long *)((long)v7 + v8 + 0x20),*(unsigned long *)((long)v7 + v8 + 0x10),*(unsigned long *)((long)v7 + v8 + 0x18));
        v8 += 800;
      } while (v1 * 800UL - v8);
    }
    if (v20 != 0xffffffffffffffff && 1 < v20)
      (**(void **)(v21 + 0x20))(v24,v22,v23);
    if (v4 != 1) { // branch-flip
      *a0 = 0;
      if (v4)
        (**(void **)(v9 + 0x20))(v12,v10,v11);
    }
    else {
      __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot21message_content_range(v3,v2,v13);
      if ((v3[0] & 1) && ((v15 == a2 || (v14 <= a2 && a2 < v15)))) {
        a0[1] = v14;
        a0[2] = v15;
        *a0 = 1;
      }
      else {
        *a0 = 0;
      }
    }
  }
  else {
    *a0 = 0;
    if (v16) {
      v8 = 0;
      v16 = 0;
      do {
        if (v5[v8] != '\xff')
          (**(void **)(*(long *)((long)v6 + v8) + 0x20))(*(unsigned long *)((long)v6 + v8 + 0x18),*(unsigned long *)((long)v6 + v8 + 8),*(unsigned long *)((long)v6 + v8 + 0x10));
        if (*(unsigned long *)((long)v7 + v8) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v7 + v8))
          (**(void **)(*(long *)((long)v7 + v8 + 8) + 0x20))(*(unsigned long *)((long)v7 + v8 + 0x20),*(unsigned long *)((long)v7 + v8 + 0x10),*(unsigned long *)((long)v7 + v8 + 0x18));
        v8 += 800;
      } while (v1 * 800UL - v8);
    }
    if (v20 != 0xffffffffffffffff && 2 <= v20)
      (**(void **)(v21 + 0x20))(v24,v22,v23);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v2);
  return;
}
