// Entry: 141f84840
// Requested addresses: 141f84840
// Status: ok

void FUN_141f84840(undefined8 param_1,longlong param_2,longlong param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 *puVar6;
  undefined1 auStack_48 [8];
  longlong *plStack_40;
  undefined4 auStack_30 [2];
  undefined8 uStack_28;
  longlong *plStack_20;
  undefined4 uStack_18;
  
  plVar4 = (longlong *)**(longlong **)(param_2 + 0x20);
  *(longlong **)(param_2 + 0x20) = *(longlong **)(param_2 + 0x20) + 1;
  *(longlong **)(param_2 + 0x30) = plVar4;
  if (plVar4 == (longlong *)0x0) {
    puVar6 = (undefined8 *)FUN_141ca3870(auStack_48,&UNK_144f3e680,&UNK_144f3e668,&UNK_144f3e638);
    auStack_30[0] = 3;
    uStack_28 = *puVar6;
    plStack_20 = (longlong *)puVar6[1];
    if (plStack_20 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_20 + 1) = (int)plStack_20[1] + 1;
      UNLOCK();
    }
    uStack_18 = *(undefined4 *)(puVar6 + 2);
    if (plStack_40 != (longlong *)0x0) {
      LOCK();
      plVar4 = plStack_40 + 1;
      lVar5 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_40)(plStack_40);
        LOCK();
        piVar1 = (int *)((longlong)plStack_40 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plStack_40 + 8))(plStack_40,1);
        }
      }
    }
    FUN_141f7f360(param_1,param_2,auStack_30);
    plVar4 = plStack_20;
    *(undefined8 *)(param_2 + 0x38) = 0;
    if (plStack_20 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_20 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_20)(plStack_20);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4,1);
        }
      }
    }
  }
  else {
    *(longlong *)(param_2 + 0x38) =
         (longlong)*(int *)((longlong)plVar4 + 0x4c) + *(longlong *)(param_2 + 0x28);
    if (param_3 != 0) {
                    /* WARNING: Could not recover jumptable at 0x000141f84983. Too many branches */
                    /* WARNING: Treating indirect jump as call */
      (**(code **)(*plVar4 + 0xd0))(plVar4,param_3);
      return;
    }
  }
  return;
}


