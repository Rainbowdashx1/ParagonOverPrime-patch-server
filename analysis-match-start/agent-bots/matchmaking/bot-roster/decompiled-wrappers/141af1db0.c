// Requested: 141af1db0
// Entry: 141af1db0
// End: 141af1deb
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141af1db0(longlong *param_1,undefined1 param_2)

{
  longlong lVar1;
  undefined8 uVar2;
  undefined1 auStackX_10 [24];
  
  lVar1 = *param_1;
  auStackX_10[0] = param_2;
  uVar2 = FUN_141f6db20(param_1,_DAT_1460ac728);
  (**(code **)(lVar1 + 0x220))(param_1,uVar2,auStackX_10);
  return;
}

