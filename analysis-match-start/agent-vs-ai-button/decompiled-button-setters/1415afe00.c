// Entry: 1415afe00
// Requested addresses: 1415afe00
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1415afe00(longlong *param_1,undefined1 param_2)

{
  longlong lVar1;
  undefined8 uVar2;
  undefined1 uStackX_10;
  undefined1 uStackX_11;
  
  lVar1 = param_1[0x4c];
  *(undefined1 *)(param_1 + 0x4c) = param_2;
  (**(code **)(*param_1 + 0x480))
            (param_1,*(undefined1 *)((longlong)param_1 + 0x261),param_2,(char)lVar1);
  uStackX_10 = *(undefined1 *)((longlong)param_1 + 0x261);
  lVar1 = *param_1;
  uStackX_11 = param_2;
  uVar2 = FUN_141f6db20(param_1,_DAT_1460ae240);
  (**(code **)(lVar1 + 0x220))(param_1,uVar2,&uStackX_10);
  return;
}


