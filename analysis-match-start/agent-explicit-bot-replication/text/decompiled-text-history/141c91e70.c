// Requested: 141c91e70
// Entry: 141c91e70
// End: 141c91eef
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 * FUN_141c91e70(undefined8 *param_1,ulonglong param_2)

{
  longlong lVar1;
  
  *param_1 = &UNK_144ef2960;
  DeleteCriticalSection(param_1 + 9);
  lVar1 = param_1[7];
  if (lVar1 != 0) {
    if (_DAT_1461119e0 == (longlong *)0x0) {
      FUN_141ca50d0();
    }
    (**(code **)(*_DAT_1461119e0 + 0x30))(_DAT_1461119e0,lVar1);
  }
  FUN_141c8ae10(param_1);
  if ((param_2 & 1) != 0) {
    FUN_141a008b0(param_1,0x70);
  }
  return param_1;
}

