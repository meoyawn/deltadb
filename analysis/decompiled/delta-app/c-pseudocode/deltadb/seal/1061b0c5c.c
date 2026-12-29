// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::seal::SealedInterval<deltadb::delta::DeltaId>>::resolve_visible_range::<delta_collections::allocator::ArcAllocator>
// Address: 0x1061b0c5c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMsa_NtCs3D23YHuNlAj_7deltadb4sealINtB6_14SealedIntervalNtNtB8_5delta7DeltaIdE21resolve_visible_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEB8_(unsigned long *a0,unsigned char *a1,long *a2)
{
  unsigned long *v1; // x10 | x9
  unsigned int v2; // w10 | w11
  unsigned char v3; // w22 | w23 | w24
  unsigned long v4 [24]; // stack - 0x118
  unsigned int v5; // w8 | w9
  unsigned long v6; // x8
  unsigned long v7; // x8
  unsigned long *v8; // x10 | x9
  unsigned long *v9; // x10 | x9
  unsigned long v10; // x22
  char v11 [12]; // w1:x0
  unsigned long v12; // stack - 0x58 | x8
  
  v3 = *a1;
  v10 = v3;
  if (v3) { // branch-flip
    if (v3 != 1) { // branch-flip
      v2 = *(unsigned int *)(*a2 + 0x20);
      if (!v2) {
        v10 = 0;
        v6 = a1[0x38];
        if (a1[0x38]) goto label_1061b0d38;
        v6 = 0;
        goto label_1061b0df4;
      }
      v5 = 0;
      v10 = 0;
      v1 = (unsigned long *)(*a2 + 0x28);
      v8 = v1;
      do {
        v9 = &v8[2];
        v5 |= (unsigned int)*v8;
        v10 = v8[1] + v10;
        v8 = v9;
      } while (v9 != &v1[v2 * 2UL]);
      if (!(v5 & 1)) goto label_1061b0d30;
    }
    else {
      v3 = a1[1];
      v12 = 0;
      v11 = __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE42offset_and_visibility_for_fragment_id_implKb0_KB39_EB8_(a2,&a1[8],1,v4);
      if (5 <= v12)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[0],v12 * 0x30,8);
      if ((SUB124(v11,8) & 0xff) != 2) {
        v10 = SUB128(v11,0) + (unsigned long)((unsigned int)(v3 == 0) & SUB124(v11,8));
        goto label_1061b0d30;
      }
    }
label_1061b0dd8:
    v7 = 0;
  }
  else {
label_1061b0d30:
    v6 = a1[0x38];
    if (a1[0x38]) {
label_1061b0d38:
      if ((int)v6 != 1) { // branch-flip
        v2 = *(unsigned int *)(*a2 + 0x20);
        if (v2) { // branch-flip
          v5 = 0;
          v6 = 0;
          v1 = (unsigned long *)(*a2 + 0x28);
          v8 = v1;
          do {
            v9 = &v8[2];
            v5 |= (unsigned int)*v8;
            v6 = v8[1] + v6;
            v8 = v9;
          } while (v9 != &v1[v2 * 2UL]);
          if (v5 & 1) goto label_1061b0dd8;
        }
        else {
          v6 = 0;
        }
      }
      else {
        v3 = a1[0x39];
        v12 = 0;
        v11 = __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE42offset_and_visibility_for_fragment_id_implKb0_KB39_EB8_(a2,&a1[0x40],1,v4);
        if (5 <= v12)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[0],v12 * 0x30,8);
        if ((SUB124(v11,8) & 0xff) == 2) goto label_1061b0dd8;
        v6 = SUB128(v11,0) + (unsigned long)((unsigned int)(v3 == 0) & SUB124(v11,8));
      }
    }
label_1061b0df4:
    a0[1] = v10;
    a0[2] = v6;
    v7 = 1;
  }
  *a0 = v7;
  return;
}
