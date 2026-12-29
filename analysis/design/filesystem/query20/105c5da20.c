// Generated c pseudocode; not original source.
// Address: 0x105c5da20; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17update_child_edgeB7_(long a0,char (*a1)[16],long *a2,long *a3) // return-dupe x2
{
  unsigned char v1; // w8
  unsigned char v2; // w9
  char v3 [80]; // stack - 0xd0
  long v4; // d0 | stack - 0x80
  long v5; // q0 | stack - 0x78
  long v6; // d1 | stack - 0x70
  long v7; // q1 | stack - 0x68
  long v8; // stack - 0x60 | x8
  char v9 [16]; // q0 | stack - 0x58
  char v10 [16]; // q1 | stack - 0x48
  unsigned long v11; // stack - 0x38 | x8
  
  v1 = *(unsigned char *)&a2[1];
  v2 = *(unsigned char *)&a3[1];
  if (v1 != 2) { // branch-flip
    if (v2 == 2) {
      v4 = *a2;
      v5 = a2[1];
      v6 = a2[2];
      v7 = a2[3];
      v8 = a2[4];
      *(unsigned __int128 *)v9 = *a1;
      *(unsigned __int128 *)v10 = a1[1];
      v11 = *(unsigned long *)a1[2];
      __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB8_9allocator12ArcAllocatorE6removeNtBZ_12ChildEdgeKeyEB11_(v3,a0 + 0x50,&v4);
      return;
    }
    if ((*(int *)&a2[4] == *(int *)&a3[4]) && (*a2 == *a3 && v1 == v2)) {
      if (v1 & 1) { // branch-flip
        if (*(long *)((long)a2 + 0x11) == *(long *)((long)a3 + 0x11) && *(long *)((long)a2 + 9) == *(long *)((long)a3 + 9))
          return;
      }
      else if ((*(long *)((long)a2 + 9) == *(long *)((long)a3 + 9) && *(long *)((long)a2 + 0x11) == *(long *)((long)a3 + 0x11)) && *(int *)((long)a2 + 0x19) == *(int *)((long)a3 + 0x19))
        return;
    }
    v4 = *a2;
    v5 = a2[1];
    v6 = a2[2];
    v7 = a2[3];
    v8 = a2[4];
    *(unsigned __int128 *)v9 = *a1;
    *(unsigned __int128 *)v10 = a1[1];
    v11 = *(unsigned long *)a1[2];
    __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB8_9allocator12ArcAllocatorE6removeNtBZ_12ChildEdgeKeyEB11_(v3,a0 + 0x50,&v4);
  }
  else if (v2 == 2)
    return;
  v4 = *a3;
  v5 = a3[1];
  v6 = a3[2];
  v7 = a3[3];
  v8 = a3[4];
  *(unsigned __int128 *)v9 = *a1;
  *(unsigned __int128 *)v10 = a1[1];
  v11 = *(unsigned long *)a1[2];
  __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorE6upsertB10_(v3,a0 + 0x50,&v4);
  return;
}
