// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::user_message_rail::UserMessageRail>::viewport_is_at_thread_end
// Address: 0x1029de85c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned int __RNvMs3_NtCs8IpwkmZUuEM_11thread_view17user_message_railNtB5_15UserMessageRail25viewport_is_at_thread_end(long a0,long a1)
{
  long v1; // stack - 0x40 | x8
  long v2; // stack - 0xd8 | x8
  char v3 [112]; // stack - 0xb0
  unsigned long v4; // x21
  unsigned __int128 v5; // x1:x0
  unsigned long v6; // stack - 0xd0
  long v7; // stack - 0x38 | x9
  
  v5 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 + 0x28,*(unsigned int *)(a0 + 0x14d0),*(unsigned int *)(a0 + 0x14d4));
  if ((SUB168(v5,0)) && ((**(void **)(SUB168(v5,8) + 0x18))(&v1), v7 == -0xc1040e2e837e64d && v1 == 0x752fbe3d67108bf1)) {
    __RNvMsf_CsjU9zNRQX3kr_7editor6NtB5_6Editor22last_prepaint_geometry(&v2,SUB168(v5,0));
    if (v2 == -1)
      return 0;
    if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2 * 0x58,8);
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCsjU9zNRQX3kr_7editor68position16DocumentPositionNtBT_23SummaryTableHitGeometryEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v3);
    v4 = *(unsigned long *)(a0 + 0x1580);
    if (!(v4 >> 0x20)) {
      v5 = __RNvMs3_NtCs8IpwkmZUuEM_11thread_view17user_message_railNtB5_15UserMessageRail13active_marker(a0,v4,a1);
      return SUB164(v5,0) & (unsigned int)(SUB164(v5,8) == (int)v4);
    }
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("assertion failed: index <= u32::MAX as usizeremote terminal control channel was closed before resizethread_view::remote_terminalInsertionIdis_base",0x2c,0x1096536f8);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread::actor_cache::ActorCacheinternal error: entered unreachable code: timeline-free common ancestor does not access storageentity releasedattempt to join into collection with len > usize::MAX",4,"editor6::Editordelta_common::model_registry::LanguageModelRegistrythread::actor_cache::ActorCacheinternal error: entered unreachable code: timeline-free common ancestor does not access storageentity releasedattempt to join into collection with len > usize::MAX",0xf,0x109651fc8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
