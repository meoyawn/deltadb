// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::WorktreeMountStore>::wait_for_external_claims::<futures_util::future::ready::Ready<core::result::Result<(), alloc::sync::Arc<anyhow::Error>>>>
// Address: 0x101139fe4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMse_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStore24wait_for_external_claimsINtNtNtCsbUEgOCc5a7I_12futures_util6future5ready5ReadyINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEECs8hsSsqM5tuH_9delta_app(void *a0,unsigned long a1,unsigned long a2)
{
  unsigned long *v1; // x8
  struct_16 *v2; // x0
  long v3; // x21
  long v4; // x22
  unsigned __int128 v5; // x1:x0
  
  v3 = ((long *)a0)[0x21];
  if (!*(long *)(v3 + 0x10)) {
    *(unsigned long *)(v3 + 0x10) = 0xffffffffffffffff;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = (struct_16 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (v2) {
      v2->field_0x0 = a1;
      v2->field_0x8 = a2;
      v5 = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputINtNtB1g_6result6ResultuINtNtB1M_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEL_EEE3newCs8hsSsqM5tuH_9delta_app(v2,0x10957f558);
      v4 = *(long *)(v3 + 0x28);
      if (v4 == *(long *)(v3 + 0x18))
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEE8grow_oneCs8hsSsqM5tuH_9delta_app(v3 + 0x18);
      v1 = (unsigned long *)(*(long *)(v3 + 0x20) + v4 * 0x10);
      *v1 = SUB168(v5,0);
      v1[1] = SUB168(v5,8);
      *(long *)(v3 + 0x28) = v4 + 1;
      *(long *)(v3 + 0x10) = *(long *)(v3 + 0x10) + 1;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109580010); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
