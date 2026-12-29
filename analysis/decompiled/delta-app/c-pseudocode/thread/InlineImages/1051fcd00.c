// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::InlineImages>::at
// Address: 0x1051fcd00; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long * __RNvMCsd3o7nXBhynO_6threadNtB2_12InlineImages2at(long a0,unsigned long a1,void *a2,unsigned long a3)
{
  char v1 [24]; // stack - 0xba0
  unsigned long v2; // stack - 0xba8 | x1
  unsigned long v3 [333]; // stack - 0xae8
  unsigned long v4 [20]; // stack - 0xb88 | w19 | w8
  long *v5; // x8
  long v6; // x8
  unsigned long v7; // x19 | x9
  unsigned long *v8; // x20
  long *v9; // x21
  unsigned __int128 v10; // x1:x0
  unsigned long v11; // stack - 0x80
  unsigned long v12; // stack - 0x78 | x8
  unsigned long *v13; // stack - 0x70 | x8
  char v14; // stack - 0x68
  
  v2 = a1;
  __RNvMsJ_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_18OrderedMapSnapshotNtNtB9_13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread11InlineImageE19entries_from_offsetB1I_(v1,a0 + 0x198,a1,a0);
  v14 = 0;
  v13 = &v2;
  do {
    do {
      if (!(unsigned int)v4[0])
        return (long *)0;
      v5 = *(long **)((long)v4 + ((unsigned long)(unsigned int)v4[0] * 0x16 + -1) * 2 * 4);
      if (*v5 != 1) {
        v9 = NULL;
        goto label_1051fce60;
      }
      v7 = *(unsigned long *)((long)v4 + (unsigned long)(unsigned int)v4[0] * 0x2c * 4);
      if (*(unsigned int *)&v5[0x2a3] <= v7) {
        v9 = NULL;
        goto label_1051fce60;
      }
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread11InlineImageEINtB16_12LastEntryKeyB1Y_ENtNtB7_9allocator11RcAllocatorE4nextB2B_(v1);
      v10 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v11,&v5[v7 * 0x1f + 0x2ab]);
    } while (SUB168(v10,0) != 1 || SUB168(v10,8) < v12);
    if (SUB168(v10,8) != *v13) {
      v9 = NULL;
      v14 = 1;
      break;
    }
    v9 = &v5[v7 * 0x1f + 0x2a4];
  } while ((v5[v7 * 0x1f + 0x2aa] != a3) || (v6 = v5[v7 * 0x1f + 0x2a9], memcmp((void *)(v6 + 0x10),a2,a3)));
label_1051fce60:
  if ((unsigned int)v4[0]) {
    v7 = (unsigned long)(unsigned int)v4[0];
    v8 = v3;
    do {
      if (*(char *)&v8[-0x13] != '\xff')
        (**(void **)(v8[-3] + 0x20))(*v8,v8[-2],v8[-1]);
      v8 = &v8[0x16];
      v7 -= 1;
    } while (v7);
  }
  return v9;
}
