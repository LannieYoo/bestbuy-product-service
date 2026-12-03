use crate::model::Product;
use crate::configuration::Settings;

pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "55-inch 4K Smart TV".to_string(),
            price: 700.0,
            description: "A 55-inch 4K television with built-in streaming apps.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 2,
            name: "Wireless Noise-Cancelling Headphones".to_string(),
            price: 250.0,
            description: "Over-ear wireless headphones that reduce outside noise.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 3,
            name: "15-inch Laptop".to_string(),
            price: 1000.0,
            description: "A 15-inch laptop with 16 GB of memory and a 512 GB drive.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 4,
            name: "Smartphone 128 GB".to_string(),
            price: 800.0,
            description: "A 6.1-inch smartphone with 128 GB of storage.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 5,
            name: "Bluetooth Speaker".to_string(),
            price: 80.0,
            description: "A small portable speaker with 12 hours of battery life.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 6,
            name: "Smartwatch".to_string(),
            price: 300.0,
            description: "A watch that tracks steps, heart rate and sleep.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 7,
            name: "Wireless Mouse".to_string(),
            price: 30.0,
            description: "A wireless mouse with a USB receiver.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 8,
            name: "Mechanical Keyboard".to_string(),
            price: 120.0,
            description: "A full-size mechanical keyboard with a number pad.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 9,
            name: "27-inch Monitor".to_string(),
            price: 330.0,
            description: "A 27-inch monitor with 1440p resolution.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 10,
            name: "USB-C Charger 65 W".to_string(),
            price: 50.0,
            description: "A 65-watt USB-C charger for laptops and phones.".to_string(),
            image: "/placeholder.png".to_string()
        }
    ]
}