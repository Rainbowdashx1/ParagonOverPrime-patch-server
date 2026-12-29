// Entry: 141f84380
// Requested addresses: 141f84380
// Status: ok

void FUN_141f84380(undefined8 param_1,longlong param_2)

{
  int *piVar1;
  int iVar2;
  byte bVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 *puVar6;
  longlong lVar7;
  longlong *plVar8;
  undefined8 uStackX_10;
  undefined1 auStack_58 [8];
  longlong *plStack_50;
  undefined4 auStack_40 [2];
  undefined8 uStack_38;
  longlong *plStack_30;
  undefined4 uStack_28;
  
  *(undefined8 *)(param_2 + 0x38) = 0;
  bVar3 = **(byte **)(param_2 + 0x20);
  *(byte **)(param_2 + 0x20) = *(byte **)(param_2 + 0x20) + 1;
  (**(code **)((ulonglong)bVar3 * 8 + 0x146194490))(*(undefined8 *)(param_2 + 0x18),param_2,0);
  if (*(longlong *)(param_2 + 0x38) == 0) {
    puVar6 = (undefined8 *)FUN_141ca3870(auStack_58,&UNK_144f3f140,&UNK_144f3e668,&UNK_144f3f110);
    auStack_40[0] = 3;
    uStack_38 = *puVar6;
    plStack_30 = (longlong *)puVar6[1];
    if (plStack_30 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_30 + 1) = (int)plStack_30[1] + 1;
      UNLOCK();
    }
    uStack_28 = *(undefined4 *)(puVar6 + 2);
    if (plStack_50 != (longlong *)0x0) {
      LOCK();
      plVar4 = plStack_50 + 1;
      lVar5 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_50)(plStack_50);
        LOCK();
        piVar1 = (int *)((longlong)plStack_50 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plStack_50 + 8))(plStack_50,1);
        }
      }
    }
    FUN_141f7f360(param_1,param_2,auStack_40);
    plVar4 = plStack_30;
    if (plStack_30 != (longlong *)0x0) {
      LOCK();
      plVar8 = plStack_30 + 1;
      lVar5 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_30)(plStack_30);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4,1);
        }
      }
    }
  }
  plVar4 = *(longlong **)(param_2 + 0x30);
  lVar5 = *(longlong *)(param_2 + 0x38);
  if ((plVar4 == (longlong *)0x0) || ((*(uint *)(plVar4[1] + 0x10) >> 0x1a & 1) == 0)) {
    plVar8 = (longlong *)0x0;
    if (plVar4 != (longlong *)0x0) {
      lVar7 = FUN_141f58f70();
      if ((plVar4[1] == lVar7) &&
         ((plVar8 = (longlong *)plVar4[0xf], plVar8 == (longlong *)0x0 ||
          ((*(uint *)(plVar8[1] + 0x10) >> 0x1a & 1) == 0)))) {
        plVar8 = (longlong *)0x0;
      }
    }
  }
  else {
    plVar8 = plVar4;
  }
  uStackX_10 = 0;
  bVar3 = **(byte **)(param_2 + 0x20);
  *(byte **)(param_2 + 0x20) = *(byte **)(param_2 + 0x20) + 1;
  (**(code **)((ulonglong)bVar3 * 8 + 0x146194490))
            (*(undefined8 *)(param_2 + 0x18),param_2,&uStackX_10);
  if (lVar5 != 0) {
    (**(code **)(*plVar8 + 0x148))(plVar8,lVar5,uStackX_10);
  }
  return;
}


