// Entry: 14198d430
// Requested addresses: 14198d430
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14198d430(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  bool bVar3;
  longlong *plVar4;
  uint uVar5;
  int iVar6;
  undefined4 uVar7;
  longlong lVar8;
  undefined8 uVar9;
  int *piVar10;
  uint uVar11;
  int iVar12;
  int *piVar13;
  longlong lVar14;
  int *piVar15;
  int *piStack_138;
  undefined8 uStack_130;
  undefined8 uStack_128;
  int iStack_120;
  undefined4 uStack_11c;
  undefined8 uStack_118;
  int iStack_110;
  undefined4 uStack_10c;
  int iStack_108;
  longlong lStack_100;
  int iStack_f8;
  undefined4 uStack_f4;
  longlong lStack_f0;
  int iStack_e8;
  undefined4 uStack_e4;
  longlong lStack_e0;
  ulonglong uStack_d8;
  longlong lStack_d0;
  ulonglong uStack_c8;
  undefined8 uStack_c0;
  longlong *plStack_b8;
  undefined4 uStack_b0;
  undefined8 uStack_a8;
  longlong *plStack_a0;
  undefined4 uStack_98;
  undefined8 uStack_90;
  int iStack_88;
  undefined4 uStack_84;
  undefined *puStack_78;
  undefined8 uStack_68;
  undefined *puStack_58;
  undefined4 uStack_50;
  undefined4 uStack_4c;
  int iStack_48;
  undefined4 uStack_44;
  
  lVar8 = *(longlong *)(param_1 + 0x280);
  if (lVar8 != 0) {
    iVar12 = *(int *)(lVar8 + 0xc);
    if (iVar12 < _DAT_1461958d4) {
      uVar11 = iVar12 >> 0x1f & 0xffff;
      uVar5 = iVar12 + uVar11;
      lVar14 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
               (longlong)(int)((uVar5 & 0xffff) - uVar11) * 0x18;
    }
    else {
      lVar14 = 0;
    }
    if ((*(uint *)(lVar14 + 8) >> 0x1d & 1) == 0) {
      FUN_1415919a0(lVar8);
      lVar8 = FUN_1414e04a0(param_1);
      lVar8 = *(longlong *)(lVar8 + 0xb0);
      if (lVar8 != 0) {
        piStack_138 = (int *)0x0;
        uStack_130 = 0;
        piVar15 = *(int **)(lVar8 + 0x10);
        piVar2 = piVar15 + (longlong)*(int *)(lVar8 + 0x18) * 10;
        if (piVar15 != piVar2) {
          piVar13 = piVar15 + 8;
          do {
            iStack_108 = *piVar15;
            lStack_100 = 0;
            iStack_f8 = piVar13[-4];
            if (iStack_f8 == 0) {
              uStack_f4 = 0;
            }
            else {
              FUN_1408132f0(&lStack_100,iStack_f8,0);
              func_0x0001443f7454(lStack_100);
            }
            lStack_f0 = 0;
            iStack_e8 = *piVar13;
            uVar9 = *(undefined8 *)(piVar13 + -2);
            if (iStack_e8 == 0) {
              uStack_e4 = 0;
            }
            else {
              FUN_1408132f0(&lStack_f0,iStack_e8,0);
              func_0x0001443f7454(lStack_f0,uVar9);
            }
            iVar12 = iStack_108;
            FUN_141ca4cc0(&uStack_a8,&lStack_f0);
            for (piVar10 = piStack_138; piVar10 != piStack_138 + (int)uStack_130;
                piVar10 = piVar10 + 1) {
              if (*piVar10 == iVar12) {
                bVar3 = true;
                goto LAB_14198d5d3;
              }
            }
            bVar3 = false;
LAB_14198d5d3:
            if (!bVar3) {
              iStack_88 = iVar12;
              uStack_68 = 0;
              uStack_90._0_4_ = (undefined4)param_1;
              uStack_90._4_4_ = (undefined4)((ulonglong)param_1 >> 0x20);
              uStack_50 = (undefined4)uStack_90;
              uStack_4c = uStack_90._4_4_;
              iStack_48 = iVar12;
              uStack_44 = uStack_84;
              puStack_58 = &UNK_1444fa268;
              puStack_78 = &UNK_14198b020;
              uStack_c0 = uStack_a8;
              plStack_b8 = plStack_a0;
              if (plStack_a0 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
                UNLOCK();
              }
              uStack_b0 = uStack_98;
              uStack_90 = param_1;
              (**(code **)(**(longlong **)(param_1 + 0x280) + 0x4a8))();
              lVar14 = (longlong)(int)uStack_130;
              iVar6 = (int)uStack_130 + 1;
              uStack_130 = CONCAT44(uStack_130._4_4_,iVar6);
              if (uStack_130._4_4_ < iVar6) {
                FUN_140813370(&piStack_138);
              }
              piStack_138[lVar14] = iVar12;
            }
            plVar4 = plStack_a0;
            if (plStack_a0 != (longlong *)0x0) {
              LOCK();
              plVar1 = plStack_a0 + 1;
              lVar14 = *plVar1;
              *(int *)plVar1 = (int)*plVar1 + -1;
              UNLOCK();
              if ((int)lVar14 == 1) {
                (**(code **)*plStack_a0)(plStack_a0);
                LOCK();
                piVar10 = (int *)((longlong)plVar4 + 0xc);
                iVar12 = *piVar10;
                *piVar10 = *piVar10 + -1;
                UNLOCK();
                if (iVar12 == 1) {
                  (**(code **)(*plVar4 + 8))(plVar4);
                }
              }
            }
            if (lStack_f0 != 0) {
              FUN_141ca4720();
            }
            if (lStack_100 != 0) {
              FUN_141ca4720();
            }
            piVar15 = piVar15 + 10;
            piVar13 = piVar13 + 10;
          } while (piVar15 != piVar2);
        }
        uVar9 = FUN_1414e04a0(param_1);
        FUN_1414dbbd0(uVar9,&lStack_d0);
        lVar14 = lStack_d0;
        uStack_128 = 0;
        iVar12 = (int)uStack_c8;
        iStack_120 = iVar12;
        if (iVar12 == 0) {
          uStack_11c = 0;
        }
        else {
          FUN_1408132f0(&uStack_128,uStack_c8 & 0xffffffff,0);
          func_0x0001443f7454(uStack_128,lVar14,(longlong)iVar12 * 2);
        }
        uVar9 = FUN_1414e04a0(param_1);
        uVar7 = FUN_1414e24a0(uVar9,&uStack_128);
        uVar9 = FUN_1414e04a0(param_1);
        FUN_1414e2640(uVar9,&lStack_e0,uVar7);
        lVar14 = lStack_e0;
        uStack_118 = 0;
        iVar12 = (int)uStack_d8;
        iStack_110 = iVar12;
        if (iVar12 == 0) {
          uStack_10c = 0;
        }
        else {
          FUN_1408132f0(&uStack_118,uStack_d8 & 0xffffffff,0);
          func_0x0001443f7454(uStack_118,lVar14,(longlong)iVar12 * 2);
        }
        FUN_1415af760(*(undefined8 *)(param_1 + 0x280),&uStack_118);
        if (0 < *(int *)(lVar8 + 0x18)) {
          FUN_1419b37f0(param_1,uVar7);
        }
        if (lStack_e0 != 0) {
          FUN_141ca4720();
        }
        if (lStack_d0 != 0) {
          FUN_141ca4720();
        }
        if (piStack_138 != (int *)0x0) {
          FUN_141ca4720();
        }
      }
    }
  }
  return;
}


