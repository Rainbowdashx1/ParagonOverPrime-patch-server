
void FUN_141cebba0(longlong param_1,longlong *param_2,undefined8 *param_3)

{
  longlong *plVar1;
  int *piVar2;
  byte bVar3;
  longlong *plVar4;
  undefined8 uVar5;
  undefined8 *puVar6;
  longlong lVar7;
  int iVar8;
  int iVar9;
  longlong lVar10;
  longlong lVar11;
  int aiStackX_10 [2];
  longlong lStack_b8;
  int iStack_b0;
  int iStack_ac;
  undefined8 uStack_a8;
  longlong *plStack_a0;
  undefined *puStack_98;
  int iStack_90;
  undefined4 uStack_8c;
  short *psStack_88;
  undefined4 uStack_80;
  undefined4 uStack_7c;
  short *psStack_78;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  undefined *puStack_68;
  ulonglong uStack_60;
  undefined8 uStack_58;
  longlong *plStack_50;
  undefined1 auStack_48 [8];
  longlong *plStack_40;
  
  lVar11 = *(longlong *)(*param_2 + 8);
  bVar3 = *(byte *)(lVar11 + 0x28);
  if ((bVar3 & 1) == 0) {
    if ((bVar3 & 2) != 0) {
      plVar4 = (longlong *)param_3[1];
      uStack_58 = *param_3;
      psStack_88 = (short *)&UNK_1444f7a80;
      uStack_80 = 0;
      puStack_68 = &UNK_1444f7a80;
      uStack_60 = uStack_60 & 0xffffffff00000000;
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
        UNLOCK();
      }
      plStack_50 = plVar4;
      lVar7 = FUN_141cd6b70();
      lVar10 = lVar7 + 8;
      EnterCriticalSection(lVar10);
      FUN_141cd4220(lVar7 + 0x80,aiStackX_10,&uStack_58);
      if (aiStackX_10[0] != -1) {
        lVar7 = (longlong)aiStackX_10[0] * 0x38 + *(longlong *)(lVar7 + 0x80);
        puVar6 = (undefined8 *)(lVar7 + 0x10);
        if (lVar7 == 0) {
          puVar6 = (undefined8 *)0x0;
        }
        if (puVar6 != (undefined8 *)0x0) {
          psStack_88 = (short *)*puVar6;
          uStack_80 = *(undefined4 *)(puVar6 + 1);
          uStack_7c = *(undefined4 *)((longlong)puVar6 + 0xc);
          puStack_68 = (undefined *)puVar6[2];
          uStack_60 = puVar6[3];
        }
      }
      if (lVar10 != 0) {
        LeaveCriticalSection(lVar10);
      }
      lVar10 = -1;
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar4 + 1;
        lVar7 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar7 == 1) {
          (**(code **)*plVar4)(plVar4);
          LOCK();
          piVar2 = (int *)((longlong)plVar4 + 0xc);
          iVar8 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar8 == 1) {
            (**(code **)(*plVar4 + 8))(plVar4,1);
          }
        }
      }
      if (*(longlong *)(lVar11 + 0x70) != 0) {
        iVar8 = 0;
        lStack_b8 = 0;
        iStack_b0 = 0;
        lVar11 = 0;
        iStack_ac = 0;
        if ((psStack_88 != (short *)0x0) && (*psStack_88 != 0)) {
          do {
            lVar10 = lVar10 + 1;
          } while (psStack_88[lVar10] != 0);
          iVar9 = (int)lVar10 + 1;
          if (0 < iVar9) {
            FUN_140813ba0(&lStack_b8,iVar9);
            iVar8 = iStack_b0;
          }
          iStack_b0 = iVar8 + iVar9;
          if (iStack_ac < iStack_b0) {
            FUN_1408136b0(&lStack_b8,iVar8);
          }
          iVar8 = iStack_b0;
          lVar11 = lStack_b8;
          FUN_141c6cfd0(lStack_b8,psStack_88,(longlong)iVar9 * 2);
        }
        puStack_98 = (undefined *)0x0;
        iStack_90 = iVar8;
        if (iVar8 == 0) {
          uStack_8c = 0;
        }
        else {
          FUN_1408132f0(&puStack_98,iVar8,0);
          func_0x0001443f7454(puStack_98,lVar11,(longlong)iVar8 * 2);
        }
        FUN_141cecbe0(&puStack_98);
        if (iStack_90 < 2) {
          psStack_78 = (short *)&UNK_1444f7a80;
          uStack_70 = 0;
        }
        else {
          uVar5 = FUN_141cdad50();
          FUN_141cd4960(uVar5,&puStack_98,&psStack_78,&uStack_70);
        }
        psStack_88 = psStack_78;
        uStack_80 = uStack_70;
        uStack_7c = uStack_6c;
        if (puStack_98 != (undefined *)0x0) {
          FUN_141ca4720();
        }
        if (lVar11 != 0) {
          FUN_141ca4720(lVar11);
        }
      }
      FUN_141ceb900(&psStack_88,*(undefined8 *)(*param_2 + 8));
      FUN_141ceb900(&puStack_68,*(undefined8 *)(*param_2 + 8));
      FUN_141c418e0(*(undefined8 *)(*param_2 + 8),param_1 + 0x10);
    }
  }
  else {
    *(undefined2 *)(param_1 + 8) = 0;
    puStack_98 = &UNK_1444f7a80;
    iStack_90 = 0;
    FUN_141ceb900(&puStack_98,*(undefined8 *)(*param_2 + 8));
    psStack_78 = (short *)&UNK_1444f7a80;
    uStack_70 = 0;
    FUN_141ceb900(&psStack_78,*(undefined8 *)(*param_2 + 8));
    FUN_141c418e0(*(undefined8 *)(*param_2 + 8),param_1 + 0x10);
    uVar5 = FUN_141cd6b70();
    puVar6 = (undefined8 *)FUN_141cd7610(uVar5,auStack_48,&puStack_98,&psStack_78,param_1 + 0x10);
    plStack_a0 = (longlong *)puVar6[1];
    uStack_a8 = *puVar6;
    if (plStack_a0 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
      UNLOCK();
    }
    if (param_3 != &uStack_a8) {
      *param_3 = uStack_a8;
      uStack_a8 = 0;
      FUN_140825a80(param_3 + 1,&plStack_a0);
    }
    plVar4 = plStack_a0;
    if (plStack_a0 != (longlong *)0x0) {
      LOCK();
      plVar1 = plStack_a0 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*plStack_a0)(plStack_a0);
        LOCK();
        piVar2 = (int *)((longlong)plVar4 + 0xc);
        iVar8 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plStack_a0 + 8))(plStack_a0,1);
        }
      }
    }
    if (plStack_40 != (longlong *)0x0) {
      LOCK();
      plVar4 = plStack_40 + 1;
      lVar11 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*plStack_40)(plStack_40);
        LOCK();
        piVar2 = (int *)((longlong)plStack_40 + 0xc);
        iVar8 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plStack_40 + 8))(plStack_40,1);
        }
      }
    }
  }
  return;
}

