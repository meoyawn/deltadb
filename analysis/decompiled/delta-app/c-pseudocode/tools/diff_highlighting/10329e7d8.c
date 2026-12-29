// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::diff_highlighting::highlight_block
// Address: 0x10329e7d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsjRfj4QlNGuc_5tools17diff_highlighting15highlight_block(struct_16 *a0,long *a1) // return-dupe
{
  unsigned long v1; // stack - 0x50 | x12 | x8
  unsigned long *v2; // stack - 0x40 | stack - 0x48 | x10
  unsigned long *v3; // stack - 0x40 | stack - 0x48 | x10
  long v4; // stack - 0x38 | x11
  unsigned long *v5; // stack - 0x30 | x9
  char *v6; // sp | stack - 0x28 | x9
  
  if (a1[2]) {
    v6 = &v1;
    v4 = *a1;
    v2 = (unsigned long *)a1[1];
    v1 = *v2;
    v5 = &v2[a1[2] * 4];
    v3 = v2;
    __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB4_9into_iter8IntoIterTjINtB4_3VecTINtNtNtB1f_3ops5range5RangemENtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameEEEENCNvNtCsjRfj4QlNGuc_5tools17diff_highlighting15highlight_block0ETmB2n_EEB43_(&a0->field_0x8,&v2);
    a0->field_0x0 = v1;
    return;
  }
  a0->field_0x8 = 0xffffffffffffffff;
  if (!*a1)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],*a1 << 5,8); // tail-call
  return;
}
