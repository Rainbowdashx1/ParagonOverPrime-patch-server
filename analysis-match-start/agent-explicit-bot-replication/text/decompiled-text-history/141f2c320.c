// Requested: 141f2c320
// Entry: 141f2c320
// End: 141f2c44d
// Status: ok

void FUN_141f2c320(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  longlong *plVar2;
  longlong lVar3;
  undefined8 uVar4;
  longlong *plVar5;
  
  plVar1 = *(longlong **)(*param_2 + 8);
  (**(code **)(*plVar1 + 0x1c0))(plVar1,param_1);
  if ((*(uint *)(param_1 + 8) >> 4 & 1) != 0) {
    *(int *)((longlong)plVar1 + 0x2c) = *(int *)((longlong)plVar1 + 0x2c) + 1;
  }
  plVar2 = *(longlong **)(param_1 + 0x10);
  if (((*(byte *)(plVar1 + 5) & 3) != 0) && ((*(byte *)(plVar1 + 5) & 0x10) == 0)) {
    lVar3 = (**(code **)(*plVar1 + 0x40))(plVar1,param_1);
    if (lVar3 == 0) {
      lVar3 = FUN_141f6e7b0();
    }
    if ((*(uint *)(param_1 + 8) >> 4 & 1) == 0) {
      plVar5 = plVar2;
    }
    else {
      plVar5 = (longlong *)plVar2[8];
    }
    (**(code **)(*plVar2 + 0x2a0))(plVar2,param_2,param_1,plVar5,lVar3,0);
    goto LAB_141f2c41c;
  }
  if (((int)plVar1[6] == 0) || ((*(byte *)((longlong)plVar1 + 0x2b) & 0x10) != 0)) {
    (**(code **)(*plVar2 + 0x290))(plVar2,param_2,param_1);
    goto LAB_141f2c41c;
  }
  lVar3 = (**(code **)(*plVar1 + 0x40))(plVar1,param_1);
  if (lVar3 == 0) {
    lVar3 = FUN_141f6e7b0();
    if (lVar3 != 0) goto LAB_141f2c3ee;
    uVar4 = 0;
  }
  else {
LAB_141f2c3ee:
    uVar4 = *(undefined8 *)(lVar3 + 0x10);
  }
  FUN_141e19550(plVar2,param_2,param_1,lVar3,uVar4);
LAB_141f2c41c:
  if ((*(uint *)(param_1 + 8) >> 4 & 1) != 0) {
    *(int *)((longlong)plVar1 + 0x2c) = *(int *)((longlong)plVar1 + 0x2c) + -1;
  }
                    /* WARNING: Could not recover jumptable at 0x000141f2c447. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*plVar1 + 0x1c8))(plVar1,param_1);
  return;
}

