// Entry: 14160c600
// Status: ok

void FUN_14160c600(undefined8 param_1)

{
  longlong lVar1;
  undefined1 auStackX_18 [16];
  undefined *puStack_18;
  undefined4 uStack_10;
  
  FUN_143d8fac0();
  lVar1 = FUN_141603c00(param_1);
  if (lVar1 != 0) {
    *(undefined1 *)(lVar1 + 0xb21) = 1;
    puStack_18 = &UNK_1415f1720;
    uStack_10 = 0;
    FUN_1415bb070(*(longlong *)(lVar1 + 0x788) + 0x180,auStackX_18,param_1,&puStack_18);
  }
  return;
}


