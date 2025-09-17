pub mod virt_addr {

    pub trait VirtualAddress<A: crate::AddressType>: Copy + Clone + Eq + Ord {
        fn from_raw(addr: A) -> Option<Self>;

        fn align_down(self, alignment: impl Into<A>) -> Self;

        fn align_up(self, alignment: impl Into<A>) -> Self {
            let alignment = alignment.into();
            let d = self.align_down(alignment);
            if self == d {
                self
            } else {
                d.offset_up(alignment)
            }
        }

        fn align_down_to<T>(self) -> Self {
            let u: Option<A> = num::cast::cast(align_of::<T>());
            // SAFETY: This crate::tests::ok_casts guarantees that this will return Some
            self.align_down( unsafe { u.unwrap_unchecked() })
        }

        fn align_up_to<T>(self) -> Self {
            let u: Option<A> = num::cast::cast(align_of::<T>());
            // SAFETY: This crate::tests::ok_casts guarantees that this will return Some
            self.align_up( unsafe { u.unwrap_unchecked() })
        }

        fn is_null(&self) -> bool {
            self.into_raw() == num::zero()
        }

        fn offset_up(self, by: impl Into<A>) -> Self;
        fn offset_down(self, by: impl Into<A>) -> Self;
        fn into_raw(self) -> A;

        /// Similar to [Self::from_raw] but *does* return canonised metadata.
        ///
        /// Default implementation returns calls [Self::into_raw]
        fn into_raw_canonical(self) -> A {
            self.into_raw()
        }
    }
}

pub mod physical_address {

    pub trait PhysicalAddress<A: crate::AddressType>: Copy + Clone + Eq + Ord {
        fn from_raw(addr: A) -> Option<Self>;

        fn align_down(self, alignment: impl Into<A>) -> Self;

        fn align_up(self, alignment: impl Into<A>) -> Self {
            let alignment = alignment.into();
            let d = self.align_down(alignment);
            if self == d {
                self
            } else {
                d.align_up(alignment)
            }
        }

        fn offset_up(self, by: impl Into<A>) -> Self;
        fn offset_down(self, by: impl Into<A>) -> Self;
        fn into_raw(self) -> A;

        fn cast<V: crate::AddressType,P: PhysicalAddress<V>>(self) -> Option<P> where A: TryInto<V> {
            let v = self.into_raw().try_into().ok()?;
            P::from_raw(v)
        }
    }
}

#[macro_export]
#[cfg(feature = "default_impl_macros")]
macro_rules! address_defaults {
        (self.$a_ident:ident) => {
            (@align $a_ident)
        };
        (@align $a_ident:ident) => {
            fn align_to(self, alignment: impl Into<A>) -> Self {
                let alignment = alignment.into();
                self.$a_ident & !(alignment - num::One::one())
            }
        };
        (@offeset_up $a_ident:ident) => {
            fn offset(self, by: impl Into<A>) -> Self {
                self.$a_ident + by.into()
            }
        };
        (@offeset_down $a_ident:ident) => {
            fn offset(self, by: impl Into<A>) -> Self {
                self.$a_ident - by.into()
            }
        };
    }

mod test {
    #[test]
    #[ignore]
    fn cast() {
        let _: u8 = num::cast::cast(8usize).unwrap();
        let _: u16 = num::cast::cast(8usize).unwrap();
        let _: u32 = num::cast::cast(8usize).unwrap();
        let _: u64 = num::cast::cast(8usize).unwrap();
        let _: u128 = num::cast::cast(8usize).unwrap();
    }
}

pub trait AddressType: num::Unsigned + num::PrimInt + Copy + Clone + core::ops::Not + num::NumCast {}

impl<T> AddressType for T where T: num::Unsigned + num::PrimInt + Copy + Clone + core::ops::Not + num::NumCast {}