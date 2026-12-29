// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::text::Text<deltadb::delta::DeltaId, delta_collections::allocator::ArcAllocator>>::apply_edit::<delta_collections::allocator::ArcAllocator>
// Address: 0x1028e0bec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMs6_NtCs3D23YHuNlAj_7deltadb4textINtB6_4TextNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE10apply_editB15_ECs8IpwkmZUuEM_11thread_view(long *a0,long a1,unsigned long a2,long *a3) // return-dupe
{
  unsigned long v1; // x27
  long v2; // x9
  unsigned long v3; // x10 | x4
  unsigned long v4; // x1
  long v5; // stack - 0x70 | x25
  long v6; // d0 | stack - 0xa8 | x8
  long v7; // stack - 0x78 | x1
  unsigned long *v8; // x0 | x22
  long v9; // x20 | x22
  unsigned long v10; // stack - 0xb0 | x23 | x8
  unsigned long *v11; // x23
  unsigned long v12; // x27 | x8
  long v13; // x28
  char v14; // stack - 0xa0 | w8
  undefined7 v15; // stack - 0x9f
  long v16; // d1 | stack - 0x98 | x8
  long v17; // q1 | stack - 0x90
  long v18; // d0 | stack - 0x88
  long v19; // q0 | stack - 0x80
  long v20; // stack - 0x70 | x25
  unsigned long v21; // stack - 0x68 | x26
  
  v10 = a3[1];
  v9 = *a3 + 0x10;
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20validate_linear_editCs8IpwkmZUuEM_11thread_view(&v6,a1,a2,v9,v10);
  if (v14 != '\x02') {
    *a0 = v6;
    a0[1] = CONCAT71(v15,v14);
    a0[2] = v16;
    a0[3] = v17;
    a0[4] = v18;
    a0[5] = v19;
    return;
  }
  __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE4editINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB2E_5slice4iter4IterTINtNtNtB2E_3ops5range5RangejEjEEEECs8IpwkmZUuEM_11thread_view(a1,a2,v9,v9 + v10 * 0x18);
  v9 = a3[3];
  if (v9) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (!v8)
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    *v8 = 0;
    v8[1] = v9;
    v10 = 1;
  }
  else {
    v10 = 0;
    v8 = (unsigned long *)0x8;
  }
  __RNvMsa_NtCs3D23YHuNlAj_7deltadb4textNtB5_13EditTextDelta8to_patch(&v6,a3);
  __RNvNtCs3D23YHuNlAj_7deltadb4text23selected_insertion_text(&v7,a3[2] + 0x10,v9,v8,v10);
  if (v16) {
    v5 = v20;
    v13 = v16 << 5;
    v11 = (unsigned long *)(CONCAT71(v15,v14) + 0x10);
    v12 = 0;
    do {
      v2 = 0;
      if (v11[-2] <= v11[-1])
        v2 = v11[-1] - v11[-2];
      v4 = *v11;
      v3 = 0;
      if (v4 <= v11[1])
        v3 = v11[1] - v4;
      v1 = v3 + v12;
      if (((CARRY8(v3,v12)) || (v21 < v1)) || ((v12 != v21 && (((v12 && (*(char *)(v5 + v12) <= '\xbf')) || ((v1 != v21 && (*(char *)(v5 + v1) <= '\xbf')))))))) {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v5,v21,v12,v1,0x10964a430);
        break;
      }
      v11 = &v11[4];
      __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceCs8IpwkmZUuEM_11thread_view(a1 + 0x118,v4,v2 + v4,v5 + v12,v3);
      v13 -= 0x20;
      v12 = v1;
    } while (v13);
  }
  *(char *)&a0[1] = 2;
  if ((v7 != -1) && (v7))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v7,1);
  if (v6)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v15,v14),v6 << 5,8);
  if (!v9)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v10 << 4,8); // tail-call
  return;
}
