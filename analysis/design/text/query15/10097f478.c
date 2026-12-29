// Generated c pseudocode; not original source.
// Address: 0x10097f478; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E26target_fragment_for_resultCs8hsSsqM5tuH_9delta_app(unsigned long *a0,void *a1)
{
  unsigned int v1; // w8
  unsigned long v2; // x1
  long *v3; // x8
  unsigned long v4; // x8
  unsigned long v5; // x8 | x9
  unsigned int *v6; // x9
  unsigned int *v7; // x9
  unsigned long *v8; // x10
  unsigned long *v9; // x10
  long v10; // x11
  long v11; // x12 | x8
  long v12; // x12
  unsigned __int128 v13; // x1:x0
  
  v1 = ((unsigned int *)a1)[0x3a];
  if (((v1) && (v3 = *(long **)((long)a1 + v1 * 0x20UL + 0xe0), *v3 == 1)) && (v5 = *(unsigned long *)((long)a1 + v1 * 0x20UL + 0xe8), v5 < *(unsigned int *)&v3[0x43])) {
    if (((unsigned int *)a1)[0x12]) {
      v7 = (unsigned int *)&v3[v5 * 0xd + 0x44];
      v10 = (unsigned long)((unsigned int *)a1)[0x12] << 3;
      v3 = ((long **)a1)[8];
      v8 = &((unsigned long *)a1)[10];
      do {
        v11 = *v3;
        v9 = &v8[1];
        v5 = *v8;
        v2 = *(unsigned int *)(v11 + 0x228);
        if (*(unsigned int *)(v11 + 0x10) & 1) goto label_10097f510;
        if (v2 <= v5)
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v5,v2,0x10953b050); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        v3 = (long *)(v11 + v5 * 8 + 0x230);
        v10 -= 8;
        v8 = v9;
      } while (v10);
    }
    v13 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778d3a2,0x28,0x10953b068);
    v2 = SUB168(v13,8);
    a0 = SUB168(v13,0);
    v5 = v4;
    v7 = v6;
    v11 = v12;
label_10097f510:
    if (((v5 < v2) && (v11 = v11 + v5 * 0x68, *(char *)&v7[0xe] == *(char *)(v11 + 0x268))) && ((*(long *)&v7[6] == *(long *)(v11 + 0x248) && (*(char *)&v7[8] == *(char *)(v11 + 0x250))))) {
      if (*(char *)&v7[8]) { // branch-flip
        if (*(long *)((long)v7 + 0x29) != *(long *)(v11 + 0x259) || *(long *)((long)v7 + 0x21) != *(long *)(v11 + 0x251)) goto label_10097f5b0;
      }
      else if ((*(long *)((long)v7 + 0x21) != *(long *)(v11 + 0x251) || *(long *)((long)v7 + 0x29) != *(long *)(v11 + 0x259)) || *(int *)((long)v7 + 0x31) != *(int *)(v11 + 0x261)) goto label_10097f5b0;
      if ((*(unsigned long *)&v7[4] <= *(unsigned long *)(v11 + 0x240)) && ((*v7 & 1 || (*(unsigned long *)(v11 + 0x240) < *(long *)&v7[2] + *(unsigned long *)&v7[4])))) {
        __RNvXsr_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(a0,v7); // tail-call
        return;
      }
    }
  }
label_10097f5b0:
  *a0 = 2;
  return;
}
