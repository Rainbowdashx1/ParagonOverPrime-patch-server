// Function: FUN_1418745e0
// Entry: 1418745e0
// Status: ok

void FUN_1418745e0(longlong param_1)

{
  longlong *plVar1;
  longlong *plVar2;
  longlong **pplVar3;
  float fVar4;
  char cVar5;
  undefined1 uVar6;
  uint uVar7;
  longlong *plVar8;
  undefined8 uVar9;
  longlong lVar10;
  longlong *plVar11;
  undefined8 *puVar12;
  uint uVar13;
  longlong lVar14;
  int iVar15;
  int iVar16;
  byte bVar17;
  ulonglong uVar18;
  byte bStackX_8;
  longlong lStack_c8;
  longlong *plStack_c0;
  undefined4 uStack_b8;
  undefined8 uStack_b0;
  undefined4 uStack_a8;
  undefined4 uStack_a4;
  undefined8 uStack_a0;
  undefined8 uStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  undefined4 uStack_80;
  undefined4 uStack_7c;
  
  plVar1 = (longlong *)(param_1 + 0x2f8);
  *(undefined4 *)(param_1 + 0x300) = 0;
  if (*(int *)(param_1 + 0x304) != 0) {
    FUN_140864850(plVar1,0);
  }
  (**(code **)(**(longlong **)(param_1 + 0x2b0) + 0x2d0))();
  FUN_14153bcd0(param_1);
  plVar8 = (longlong *)FUN_14153c120(&uStack_b0,param_1,*(undefined8 *)(param_1 + 0x2b8));
  plVar2 = (longlong *)(param_1 + 0x2c0);
  if (plVar2 != plVar8) {
    if (*plVar2 != 0) {
      FUN_141ca4720();
    }
    *plVar2 = *plVar8;
    *plVar8 = 0;
    *(int *)(param_1 + 0x2c8) = (int)plVar8[1];
    *(undefined4 *)(param_1 + 0x2cc) = *(undefined4 *)((longlong)plVar8 + 0xc);
    plVar8[1] = 0;
  }
  if (uStack_b0 != (code *)0x0) {
    FUN_141ca4720();
  }
  FUN_14189ab90(param_1,plVar2);
  FUN_14152fe20(&lStack_c8,param_1,*(undefined8 *)(param_1 + 0x2b8));
  *(undefined1 *)(param_1 + 0x2d0) = 0;
  iVar16 = -1;
  uVar18 = 0;
  bVar17 = 0;
  bStackX_8 = 0;
  if (0 < *(int *)(param_1 + 0x2c8)) {
    if (*(int *)(param_1 + 0x2c8) < 1) goto code_r0x000141874ab8;
    do {
      bVar17 = (byte)uVar18;
      lVar10 = *plVar2;
      uVar9 = FUN_14153bcd0(param_1);
      cVar5 = FUN_14153fe20(uVar9,*(undefined8 *)(lVar10 + uVar18 * 8));
      if (cVar5 == '\0') {
        iVar16 = iVar16 + 1;
        if ((*(longlong *)(param_1 + 0x2f0) == 0) || (lVar10 = FUN_141b465e0(), lVar10 == 0)) {
code_r0x000141874763:
          lVar14 = 0;
        }
        else {
          lVar14 = *(longlong *)(param_1 + 0x2f0);
          if ((*(int *)(lVar14 + 0x38) < *(int *)(lVar10 + 0x38)) ||
             (*(longlong *)(*(longlong *)(lVar14 + 0x30) + (longlong)*(int *)(lVar10 + 0x38) * 8) !=
              lVar10 + 0x30)) goto code_r0x000141874763;
        }
        lVar10 = FUN_14314c2a0(param_1,lVar14,0);
        if (lVar10 != 0) {
          lVar14 = FUN_141b465e0();
          if ((*(int *)(lVar14 + 0x38) <= *(int *)(*(longlong *)(lVar10 + 0x10) + 0x38)) &&
             (*(longlong *)
               (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) +
               (longlong)*(int *)(lVar14 + 0x38) * 8) == lVar14 + 0x30)) {
            iVar15 = *(int *)(lVar10 + 0xc);
            if (iVar15 < iRam00000001461958d4) {
              uVar13 = iVar15 >> 0x1f & 0xffff;
              uVar7 = iVar15 + uVar13;
              lVar14 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
                       (longlong)(int)((uVar7 & 0xffff) - uVar13) * 0x18;
            }
            else {
              lVar14 = 0;
            }
            if ((*(uint *)(lVar14 + 8) >> 0x1d & 1) == 0) {
              lVar14 = *plVar2;
              if (*(longlong *)(lVar14 + uVar18 * 8) == lStack_c8) {
                cVar5 = '\x01';
              }
              else {
                uVar9 = func_0x0001414ddc50(param_1);
                cVar5 = FUN_1414eccc0(uVar9,1,*(undefined8 *)(lVar14 + uVar18 * 8));
              }
              if (cRam00000001460a3300 != '\0') {
                cVar5 = '\x01';
              }
              fVar4 = *(float *)(param_1 + 0x2d4);
              *(undefined1 *)(lVar10 + 0x298) = *(undefined1 *)(param_1 + 0x2c8);
              lVar14 = *plVar2;
              uVar9 = FUN_14153bcd0(param_1);
              uVar6 = FUN_14153fdd0(uVar9,*(undefined8 *)(lVar14 + uVar18 * 8));
              *(undefined1 *)(lVar10 + 0x2a6) = uVar6;
              FUN_141b48900(lVar10,uVar6);
              *(undefined8 *)(lVar10 + 0x29c) = *(undefined8 *)(*plVar2 + uVar18 * 8);
              *(char *)(lVar10 + 0x2a4) = cVar5;
              lVar14 = FUN_141a54d80(lVar10,*(undefined1 *)(lVar10 + 0x2d0));
              if (lVar14 != 0) {
                FUN_1415afae0(*(undefined8 *)(lVar10 + 0x260),lVar14);
                if ((*(char *)(lVar10 + 0x2a6) == '\0') && (cVar5 != '\0')) {
                  uVar9 = 0;
                }
                else {
                  uVar9 = 1;
                }
                FUN_1415b0e40(*(undefined8 *)(lVar10 + 0x260),uVar9);
              }
              func_0x0001431966c0(lVar10,(float)iVar16 * fVar4);
              uStack_b0 = FUN_141891420;
              uStack_a8 = 0;
              pplVar3 = (longlong **)(lVar10 + 0x278);
              plStack_c0 = (longlong *)0x0;
              uStack_b8 = 0;
              plVar8 = (longlong *)FUN_141cb53c0(0,0x30,0);
              iVar15 = 3;
              uStack_b8 = 3;
              plStack_c0 = plVar8;
              if (plVar8 != (longlong *)0x0) {
                *plVar8 = (longlong)&UNK_1444f7988;
                lVar14 = func_0x000141c467c0();
                plVar8[2] = lVar14;
                *plVar8 = (longlong)&UNK_144501b50;
                FUN_141f88ac0(plVar8 + 3,param_1);
                *(undefined4 *)(plVar8 + 4) = (undefined4)uStack_b0;
                *(undefined4 *)((longlong)plVar8 + 0x24) = uStack_b0._4_4_;
                *(undefined4 *)(plVar8 + 5) = uStack_a8;
                *(undefined4 *)((longlong)plVar8 + 0x2c) = uStack_a4;
              }
              if (&plStack_c0 != pplVar3) {
                if (plVar8 == (longlong *)0x0) {
                  if ((*(int *)(lVar10 + 0x280) != 0) &&
                     (plVar11 = *pplVar3, plVar11 != (longlong *)0x0)) {
                    (**(code **)*plVar11)(plVar11,0);
                    if (*pplVar3 != (longlong *)0x0) {
                      plVar11 = (longlong *)FUN_141cb53c0(*pplVar3,0,0);
                      *pplVar3 = plVar11;
                    }
                    *(undefined4 *)(lVar10 + 0x280) = 0;
                  }
                }
                else {
                  (**(code **)(*plVar8 + 0x40))(plVar8,pplVar3);
                }
              }
              puVar12 = (undefined8 *)0x0;
              if (plVar8 != (longlong *)0x0) {
                (**(code **)*plVar8)(plVar8,0);
                puVar12 = (undefined8 *)FUN_141cb53c0(plVar8,0,0);
                iVar15 = 0;
              }
              if ((iVar15 != 0) && (puVar12 != (undefined8 *)0x0)) {
                (**(code **)*puVar12)(puVar12,0);
                puVar12 = (undefined8 *)FUN_141cb53c0(puVar12,0,0);
                uStack_b8 = 0;
              }
              if (puVar12 != (undefined8 *)0x0) {
                FUN_141ca4720(puVar12);
              }
              *(undefined4 *)(lVar10 + 0x2a8) = *(undefined4 *)(param_1 + 0x2d4);
              *(longlong *)(lVar10 + 0x2c8) = param_1;
              iVar15 = *(int *)(param_1 + 0x300);
              *(int *)(param_1 + 0x300) = iVar15 + 1;
              if (*(int *)(param_1 + 0x304) < iVar15 + 1) {
                FUN_1408133f0(plVar1,iVar15);
              }
              *(longlong *)(*plVar1 + (longlong)iVar15 * 8) = lVar10;
              lVar10 = FUN_1431392b0(*(undefined8 *)(param_1 + 0x2b0),lVar10);
              if (lVar10 != 0) {
                uStack_a0 = 0;
                uStack_98 = 0;
                uStack_90 = 0x3f0000003f000000;
                uStack_88 = 0x3f0000003f000000;
                uStack_80 = 0x3f000000;
                uStack_7c = 0x3f000000;
                FUN_1431939a0(lVar10,&uStack_a0);
                FUN_14318ed20(lVar10,1);
              }
              bVar17 = bStackX_8;
            }
          }
        }
      }
code_r0x000141874ab8:
      bStackX_8 = bVar17 + 1;
      uVar18 = (ulonglong)bStackX_8;
    } while ((int)(uint)bStackX_8 < *(int *)(param_1 + 0x2c8));
  }
  FUN_14189b080(param_1,0);
  return;
}


