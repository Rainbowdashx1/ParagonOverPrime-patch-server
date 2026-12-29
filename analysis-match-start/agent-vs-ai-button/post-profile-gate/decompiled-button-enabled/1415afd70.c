// Entry: 1415afd70
// Requested addresses: 1415afd70
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1415afd70(longlong *param_1,undefined8 param_2)

{
  char cVar1;
  longlong lVar2;
  undefined8 uVar3;
  
  cVar1 = *(char *)((longlong)param_1 + 0x261);
  *(char *)((longlong)param_1 + 0x261) = (char)param_2;
  (**(code **)(*param_1 + 0x480))(param_1,param_2,(char)param_1[0x4c],(char)param_1[0x4c]);
  FUN_141b14130(param_1,*(undefined1 *)((longlong)param_1 + 0x261),(char)param_1[0x4c]);
  if (cVar1 != (char)param_2) {
    if (*(char *)((longlong)param_1 + 0x261) != '\0') {
      lVar2 = *param_1;
      uVar3 = FUN_141f6db20(param_1,_DAT_1460ae238);
                    /* WARNING: Could not recover jumptable at 0x000141b14126. Too many branches */
                    /* WARNING: Treating indirect jump as call */
      (**(code **)(lVar2 + 0x220))(param_1,uVar3,0);
      return;
    }
    FUN_141b141c0();
  }
  return;
}


