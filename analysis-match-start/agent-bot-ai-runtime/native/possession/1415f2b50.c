// Entry: 1415f2b50
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1415f2b50(longlong *param_1)

{
  longlong *plVar1;
  longlong lVar2;
  longlong lVar3;
  undefined8 uVar4;
  
  FUN_14338c230();
  lVar2 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar2 = *(longlong *)(lVar2 + 0x120);
  if (lVar2 != 0) {
    lVar3 = FUN_141ad0c00();
    if (((*(int *)(lVar3 + 0x38) <= *(int *)(*(longlong *)(lVar2 + 0x10) + 0x38)) &&
        (*(longlong *)
          (*(longlong *)(*(longlong *)(lVar2 + 0x10) + 0x30) + (longlong)*(int *)(lVar3 + 0x38) * 8)
         == lVar3 + 0x30)) && (_DAT_145d750ac - 1U < 2)) {
      plVar1 = *(longlong **)(lVar2 + 0x280);
      lVar2 = *plVar1;
      uVar4 = FUN_141f6db20(plVar1,_DAT_1460b6778);
                    /* WARNING: Could not recover jumptable at 0x000141bbd156. Too many branches */
                    /* WARNING: Treating indirect jump as call */
      (**(code **)(lVar2 + 0x220))(plVar1,uVar4,0);
      return;
    }
  }
  return;
}


